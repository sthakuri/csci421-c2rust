// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let mut i = 0;
    let str_len = str.len();
    let dest_len = dest.len();
    let npad = if str_len < min_len { min_len - str_len } else { 0 };

    if dest_len < npad + str_len {
        return npad + str_len;
    }

    while i < npad {
        dest[i] = padding[i % padding.len()];
        i += 1;
    }

    let str_bytes = str.as_bytes();
    for j in 0..str_len {
        dest[npad + j] = str_bytes[j];
    }

    dest[npad + str_len] = b'\0';
    npad + str_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leftpad() {
        let mut buffer = vec![0; 10];
        assert_eq!(leftpad("hello", " ", 5, &mut buffer), 5);
        assert_eq!(&buffer[..5], b"hello");

        let mut buffer = vec![0; 10];
        assert_eq!(leftpad("hello", "*", 10, &mut buffer), 10);
        assert_eq!(&buffer[..10], b"*****hello\0");

        let mut buffer = vec![0; 5];
        assert_eq!(leftpad("hello", "*", 10, &mut buffer), 5);
        assert_eq!(&buffer[..5], b"hello");
    }
}
