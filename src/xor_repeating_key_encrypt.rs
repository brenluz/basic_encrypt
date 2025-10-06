#![allow(dead_code)]

pub fn encrypt_repeating_key_xor(input: &str, key: &str) -> String {
    let input_bytes = input.as_bytes();
    let key_bytes = key.as_bytes();
    let key_length = key_bytes.len();

    let xored_bytes: Vec<u8> = input_bytes
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ key_bytes[i % key_length])
        .collect();

    hex::encode(xored_bytes)
}

pub fn decrypt_repeating_key_xor(input: &str, key: &str) -> String {
    let input_bytes = hex::decode(input).unwrap_or_else(|_| {
        eprintln!("Invalid hex input");
        Vec::new()
    });
    let key_bytes = key.as_bytes();
    let key_length = key_bytes.len();

    let xored_bytes: Vec<u8> = input_bytes
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ key_bytes[i % key_length])
        .collect();

    String::from_utf8_lossy(&xored_bytes).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_repeating_key_xor() {
        let plaintext = "Burning 'em, if you ain't quick and nimble\nI go crazy when I hear a cymbal";
        let key = "ICE";
        let expected_ciphertext = "0b3637272a2b2e63622c2e69692a23693a2a3c6324202d623d63343c2a26226324272765272a282b2f20430a652e2c652a3124333a653e2b2027630c692b20283165286326302e27282f";

        let ciphertext = encrypt_repeating_key_xor(plaintext, key);
        assert_eq!(ciphertext, expected_ciphertext);

        let decrypted_plaintext = decrypt_repeating_key_xor(&ciphertext, key);
        assert_eq!(decrypted_plaintext, plaintext);
    }
}