#![allow(dead_code)]

fn find_best_key_size(input: &str) -> u8 {
    let mut smallest_distance: f32 = f32::MAX;
    let mut best_key_size = 0;
    for key_size in 2..=40 {
        // Calculate the normalized Hamming distance for the first few blocks of the given key size
        if input.len() < key_size * 2 {
            continue; // Skip if the input is too short for this key size
        }
        let byte = input.as_bytes()[0..key_size].to_vec();
        let byte2 = input.as_bytes()[key_size..key_size * 2].to_vec();
        let distance = hamming_distance(
            String::from_utf8_lossy(&byte).to_string(),
            String::from_utf8_lossy(&byte2).to_string(),
        ) as f32 / key_size as f32;

        if distance < smallest_distance {
            best_key_size = key_size;
            smallest_distance = distance;
        }
    }
    best_key_size as u8
}

fn hamming_distance(string: String, string2: String) -> u32 {
    let bytes1 = string.as_bytes();
    let bytes2 = string2.as_bytes();
    let distance: u32 = bytes1
        .iter()
        .zip(bytes2.iter())
        .map(|(b1, b2)| (b1 ^ b2).count_ones())
        .sum();
    distance
}

#[cfg(test)]
mod tests {
    use crate::xor_repeating_key_encrypt;
    use super::*;

    #[test]
    fn test_hamming_distance() {
        let string1 = String::from("this is a test");
        let string2 = String::from("wokka wokka!!!");
        let distance = hamming_distance(string1, string2);
        assert_eq!(distance, 37);
    }

    #[test]
    fn test_find_best_key_size(){
        let input = "Hello, this is a test string for repeating key XOR encryption.";
        let enc_string = xor_repeating_key_encrypt::encrypt_repeating_key_xor(input, "123456789");
        let key_size = find_best_key_size(&enc_string);
        assert_eq!(key_size, 7); // The best key size for this input should be 3
    }
}