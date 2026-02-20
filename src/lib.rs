pub fn bubble_sort(arr: &mut Vec<i32>) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n - 1 - i {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

pub fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let mut low = 0;
    let mut high = arr.len();
    while low < high {
        let mid = low + (high - low) / 2;
        match arr[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }
    None
}

pub fn caesar_cipher(text: &str, shift: u8) -> String {
    text.chars().map(|c| {
        if c.is_ascii_alphabetic() {
            let base = if c.is_uppercase() { b'A' } else { b'a' };
            let shifted = (c as u8 - base + shift) % 26 + base;
            shifted as char
        } else {
            c
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble_sort() {
        let mut v = vec![5, 3, 8, 1, 2];
        bubble_sort(&mut v);
        assert_eq!(v, vec![1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_binary_search() {
        let arr = vec![1, 3, 5, 7, 9];
        assert_eq!(binary_search(&arr, 5), Some(2));
        assert_eq!(binary_search(&arr, 4), None);
    }

    #[test]
    fn test_caesar_cipher() {
        assert_eq!(caesar_cipher("Hello", 3), "Khoor");
        assert_eq!(caesar_cipher("xyz", 3), "abc");
    }
}
