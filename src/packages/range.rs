//! Intersect stable Git requirements without consulting a moving tag list.
//! A range consists of a floor and a fixed prefix. The intersection, if
//! nonempty, has the higher floor and the longer prefix.
use super::{compatible, fixed, remote, version};

enum Requirement<'a> {
    Range([u64; 3], bool),
    Tag(&'a str, [u64; 3]),
}

fn parse(rev: &str) -> Option<Requirement<'_>> {
    if rev.starts_with(['^', '~']) {
        return Some(Requirement::Range(
            version(&rev[1..])?,
            rev.starts_with('~'),
        ));
    }
    let tag = rev.strip_prefix("refs/tags/").unwrap_or(rev);
    Some(Requirement::Tag(tag, version(tag)?))
}

pub(super) fn intersect(a: &str, b: &str) -> Option<String> {
    if a == b {
        return Some(a.into());
    }
    let (left, right) = (remote(a)?, remote(b)?);
    if left.url != right.url || left.subdir != right.subdir {
        return None;
    }
    use Requirement::*;
    let selector = match (parse(left.revision)?, parse(right.revision)?) {
        (Range(x, tx), Range(y, ty)) => {
            let [major, minor, patch] = x.max(y);
            let floor = [major, minor, patch];
            if !compatible(x, floor, tx) || !compatible(y, floor, ty) {
                return None;
            }
            let prefix = fixed(x, tx).max(fixed(y, ty));
            let op = if fixed(floor, false) == prefix {
                '^'
            } else {
                '~'
            };
            format!("{op}{major}.{minor}.{patch}")
        }
        (Tag(t, v), Range(base, tilde)) | (Range(base, tilde), Tag(t, v))
            if compatible(base, v, tilde) =>
        {
            format!("refs/tags/{t}")
        }
        (Tag(t, _), Tag(u, _)) if t == u => format!("refs/tags/{t}"),
        _ => return None,
    };
    let mut source = format!("git+{}#{selector}", left.url);
    if !left.subdir.is_empty() {
        source.push(':');
        source.push_str(left.subdir);
    }
    Some(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intersection_is_order_independent_and_preserves_the_package_path() {
        let src = |s: &str| format!("git+https://host/lib.git#{s}:core");
        for (a, b, want) in [
            ("^1.2.1", "~1.3.0", "~1.3.0"),
            ("~1.2.0", "^1.2.7", "~1.2.7"),
            ("^0.3.0", "~0.3.1", "^0.3.1"),
            ("^0.0.2", "~0.0.1", "^0.0.2"),
            ("^1.2.0", "v1.4.0", "refs/tags/v1.4.0"),
        ] {
            assert_eq!(intersect(&src(a), &src(b)), Some(src(want)));
            assert_eq!(intersect(&src(b), &src(a)), Some(src(want)));
        }
        for (a, b) in [
            ("^1.3.0", "~1.2.0"),
            ("^0.2.0", "^0.3.0"),
            ("^0.0.1", "^0.0.2"),
            ("main", "^1.0.0"),
            ("v1.0.0", "^1.1.0"),
        ] {
            assert_eq!(intersect(&src(a), &src(b)), None);
        }
        assert_eq!(
            intersect(&src("^1.0.0"), &src("^1.0.0").replace(":core", ":other")),
            None
        );
    }
}
