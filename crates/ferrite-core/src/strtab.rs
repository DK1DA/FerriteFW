//! String tables as one string: a list's items NUL-separated in flash instead of a table of 8-byte slices.

/// Item `i` of a NUL-separated list (None past the end).
#[inline(never)]
pub fn nth(list: &'static str, i: usize) -> Option<&'static str> {
    let b = list.as_bytes();
    let (mut start, mut k) = (0, 0);
    for (j, &c) in b.iter().enumerate() {
        if c == 0 {
            if k == i {
                return list.get(start..j);
            }
            k += 1;
            start = j + 1;
        }
    }
    if k == i { list.get(start..) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_by_number() {
        let l = "\0News\0Sport";
        assert_eq!((nth(l, 0), nth(l, 1), nth(l, 2), nth(l, 3)), (Some(""), Some("News"), Some("Sport"), None));
    }
}
