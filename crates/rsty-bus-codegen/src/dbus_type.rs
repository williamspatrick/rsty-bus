use anyhow::{bail, Result};

/// Parsed D-Bus type from YAML `type` strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbusType {
    Byte,
    Boolean,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Size,
    Ssize,
    Double,
    UnixFd,
    String,
    ObjectPath,
    Signature,
    Array(Box<DbusType>),
    Set(Box<DbusType>),
    Dict(Box<DbusType>, Box<DbusType>),
    Struct(Vec<DbusType>),
    Variant(Vec<DbusType>),
    Enum(String),
}

pub fn parse(s: &str) -> Result<DbusType> {
    parse_depth(s, 0)
}

const MAX_TYPE_DEPTH: usize = 32;
const MAX_TYPE_LEN: usize = 4096;

fn parse_depth(s: &str, depth: usize) -> Result<DbusType> {
    if depth > MAX_TYPE_DEPTH {
        anyhow::bail!("type nesting exceeds limit: {s}");
    }
    if s.len() > MAX_TYPE_LEN {
        anyhow::bail!("type string too long");
    }
    let s = s.trim();
    let (head, rest) = split_head(s);
    match head {
        "byte" => leaf(s, rest, DbusType::Byte),
        "boolean" => leaf(s, rest, DbusType::Boolean),
        "int16" => leaf(s, rest, DbusType::Int16),
        "uint16" => leaf(s, rest, DbusType::UInt16),
        "int32" => leaf(s, rest, DbusType::Int32),
        "uint32" => leaf(s, rest, DbusType::UInt32),
        "int64" => leaf(s, rest, DbusType::Int64),
        "uint64" => leaf(s, rest, DbusType::UInt64),
        "size" => leaf(s, rest, DbusType::Size),
        "ssize" => leaf(s, rest, DbusType::Ssize),
        "double" => leaf(s, rest, DbusType::Double),
        "unixfd" => leaf(s, rest, DbusType::UnixFd),
        "string" => leaf(s, rest, DbusType::String),
        "object_path" => leaf(s, rest, DbusType::ObjectPath),
        "signature" => leaf(s, rest, DbusType::Signature),
        "array" => {
            let args = bracket_args(s, rest)?;
            if args.len() != 1 {
                bail!("array expects 1 arg: {s}");
            }
            Ok(DbusType::Array(Box::new(parse_depth(&args[0], depth + 1)?)))
        }
        "set" => {
            let args = bracket_args(s, rest)?;
            if args.len() != 1 {
                bail!("set expects 1 arg: {s}");
            }
            Ok(DbusType::Set(Box::new(parse_depth(&args[0], depth + 1)?)))
        }
        "dict" => {
            let args = bracket_args(s, rest)?;
            if args.len() != 2 {
                bail!("dict expects 2 args: {s}");
            }
            Ok(DbusType::Dict(
                Box::new(parse_depth(&args[0], depth + 1)?),
                Box::new(parse_depth(&args[1], depth + 1)?),
            ))
        }
        "struct" => {
            let args = bracket_args(s, rest)?;
            Ok(DbusType::Struct(
                args.iter()
                    .map(|a| parse_depth(a, depth + 1))
                    .collect::<Result<_>>()?,
            ))
        }
        "variant" => {
            let args = bracket_args(s, rest)?;
            Ok(DbusType::Variant(
                args.iter()
                    .map(|a| parse_depth(a, depth + 1))
                    .collect::<Result<_>>()?,
            ))
        }
        "enum" => {
            let args = bracket_args(s, rest)?;
            if args.len() != 1 {
                bail!("enum expects 1 arg: {s}");
            }
            Ok(DbusType::Enum(args[0].trim().to_string()))
        }
        other => bail!("unknown type: {other} in {s}"),
    }
}

fn leaf(s: &str, rest: Option<&str>, t: DbusType) -> Result<DbusType> {
    if rest.is_some() {
        bail!("unexpected brackets: {s}");
    }
    Ok(t)
}

fn split_head(s: &str) -> (&str, Option<&str>) {
    match s.find('[') {
        Some(i) => (s[..i].trim(), Some(&s[i..])),
        None => (s, None),
    }
}

fn bracket_args(s: &str, rest: Option<&str>) -> Result<Vec<String>> {
    let r = rest
        .ok_or_else(|| anyhow::anyhow!("missing brackets: {s}"))?
        .trim();
    if !r.ends_with(']') {
        bail!("unbalanced brackets: {s}");
    }
    let inner = &r[1..r.len() - 1];
    split_top_level(inner)
}

fn split_top_level(s: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '[' => {
                depth += 1;
                cur.push(c);
            }
            ']' => {
                if depth == 0 {
                    bail!("unbalanced ] in {s}");
                }
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if depth != 0 {
        bail!("unbalanced brackets in {s}");
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases() {
        assert_eq!(parse("byte").unwrap(), DbusType::Byte);
        assert_eq!(parse("string").unwrap(), DbusType::String);
        assert_eq!(parse("uint64").unwrap(), DbusType::UInt64);
        assert_eq!(parse("object_path").unwrap(), DbusType::ObjectPath);
        assert_eq!(parse("unixfd").unwrap(), DbusType::UnixFd);
    }

    #[test]
    fn nested_array_dict() {
        assert_eq!(
            parse("array[string]").unwrap(),
            DbusType::Array(Box::new(DbusType::String))
        );
        assert_eq!(
            parse("dict[string, uint32]").unwrap(),
            DbusType::Dict(Box::new(DbusType::String), Box::new(DbusType::UInt32))
        );
    }

    #[test]
    fn nested_struct() {
        let t = parse("struct[string, array[uint32]]").unwrap();
        assert!(matches!(t, DbusType::Struct(_)));
    }

    #[test]
    fn enum_self_and_full() {
        assert_eq!(
            parse("enum[self.Unit]").unwrap(),
            DbusType::Enum("self.Unit".into())
        );
        assert_eq!(
            parse("enum[xyz.openbmc_project.Software.ApplyTime.RequestedApplyTimes]").unwrap(),
            DbusType::Enum("xyz.openbmc_project.Software.ApplyTime.RequestedApplyTimes".into())
        );
    }

    #[test]
    fn set_and_variant() {
        assert!(matches!(parse("set[string]").unwrap(), DbusType::Set(_)));
        assert!(matches!(
            parse("variant[string, double]").unwrap(),
            DbusType::Variant(_)
        ));
    }

    #[test]
    fn deeply_nested() {
        let t = parse("dict[string, struct[enum[self.U], array[double]]]").unwrap();
        assert!(matches!(t, DbusType::Dict(_, _)));
    }

    #[test]
    fn rejects_unknown() {
        assert!(parse("frobnicate").is_err());
    }

    #[test]
    fn rejects_bad_arity() {
        assert!(parse("array[string, int32]").is_err());
        assert!(parse("dict[string]").is_err());
    }

    #[test]
    fn rejects_unbalanced() {
        assert!(parse("array[string").is_err());
    }

    #[test]
    fn tolerates_surrounding_whitespace() {
        assert_eq!(
            parse("enum [self.SystemImpact]").unwrap(),
            DbusType::Enum("self.SystemImpact".into())
        );
        assert_eq!(
            parse("dict[ string , uint32 ]").unwrap(),
            DbusType::Dict(Box::new(DbusType::String), Box::new(DbusType::UInt32))
        );
        assert_eq!(
            parse("  array[string]  ").unwrap(),
            DbusType::Array(Box::new(DbusType::String))
        );
    }
}
