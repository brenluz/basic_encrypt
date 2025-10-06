#![allow(dead_code)]

mod xor_repeating_key_encrypt;
mod break_repeating_key_xor;

use base64::engine::general_purpose;
use base64::Engine;


fn main() {
    let string = "Hello World, this is a test string for repeating key xor encryption!";
    let enc_string = xor_repeating_key_encrypt::encrypt_repeating_key_xor(string, "123456789");
    println!("{}", enc_string);
}

#[allow(dead_code)]
pub fn fixed_xor(string1: &str, string2: &str) -> String {

    let bytes1 = hex::decode(string1).unwrap_or_else(|_| {
        eprintln!("Invalid hex input 1");
        Vec::new()
    });
    let bytes2 = hex::decode(string2).unwrap_or_else(|_| {
        eprintln!("Invalid hex input 2");
        Vec::new()
    });

    let xored_bytes: Vec<u8> = bytes1.iter().zip(bytes2.iter()).map(|(b1, b2)| b1 ^ b2).collect();
    let xored_hex = hex::encode(xored_bytes);
    xored_hex
}
#[allow(dead_code)]
fn to_base_64(string: &str) -> String {
    println!("Enter hex string to convert to base64:");

    let string = string.trim();

    let bytes = hex::decode(string).unwrap_or_else(|_| {
        eprintln!("Invalid hex input");
        Vec::new()
    });
    let string_base64 = general_purpose::STANDARD.encode(bytes);
    string_base64
}

fn letter_frequency_score(input: &str) -> f32 {
    const CHARACTER_FREQUENCY: [(f32,&str); 27] = [
        (8.12, "a"),
        (1.49, "b"),
        (2.71, "c"),
        (4.32, "d"),
        (12.02, "e"),
        (2.30, "f"),
        (2.03, "g"),
        (5.92, "h"),
        (7.31, "i"),
        (0.10, "j"),
        (0.69, "k"),
        (3.98, "l"),
        (2.61, "m"),
        (6.95, "n"),
        (7.68, "o"),
        (1.82, "p"),
        (0.11, "q"),
        (6.02, "r"),
        (6.28, "s"),
        (9.06, "t"),
        (2.76, "u"),
        (0.98, "v"),
        (2.36, "w"),
        (0.15, "x"),
        (1.97, "y"),
        (0.07, "z"),
        (13.00, " "),
    ];
    let mut score = 0.0;
    for c in input.chars() {
        let c = c.to_ascii_lowercase();
        for &(freq, ch) in CHARACTER_FREQUENCY.iter() {
            if c.to_string() == ch {
                score += freq;
                break;
            }
        }
    }
    score
}

fn calculate_best_xord_string(string: &str) -> (String, f32) {
    let mut decoded_strings: Vec<(String, f32)>= Vec::new();
    for key in 0..=255 {
        let xored_string = xor_with_key(string, key);
        let score = letter_frequency_score(&xored_string);
        decoded_strings.push((xored_string, score));
    }
    decoded_strings.sort_by(|a, b| b.1.total_cmp(&a.1));

    let return_value = decoded_strings[0].clone();

    return_value
}

fn xor_with_key(input: &str, key: u8) -> String {
    let decoded_input = hex::decode(input).unwrap_or_else(|_| {
        eprintln!("Invalid hex input");
        Vec::new()
    });
    let xored_bytes: Vec<u8> = decoded_input.iter().map(|&b| b ^ key).collect();
    String::from_utf8_lossy(&xored_bytes).to_string()
}

fn find_ecrypted_string(string_array: Vec<String>) -> (String, f32) {
    let mut best_string = String::new();
    let mut best_score = 0.0;

    for string in string_array {
        let (decoded_string, score) = calculate_best_xord_string(&*string);
        if score > best_score {
            best_score = score;
            best_string = decoded_string;
        }
    }
    (best_string, best_score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_xor() {
        let string1 = "1c0111001f010100061a024b53535009181c";
        let string2 = "686974207468652062756c6c277320657965";
        let expected_result = "746865206b696420646f6e277420706c6179";
        let result = fixed_xor(string1, string2);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn test_to_base_64() {
        let hex_string = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";
        let expected_base64 = "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t";
        let base64_string = to_base_64(hex_string);
        assert_eq!(base64_string, expected_base64);
    }

    #[test]
    fn test_letter_frequency_score() {
        let input = "Hello World";
        let score = letter_frequency_score(input);
        assert!(score > 0.0);
    }

    #[test]
    fn test_xor_with_key() {
        let input = "6C4148484B0804734B56484005";

        let key = 36; // ASCII 'X'
        let expected_output = "Hello, World!";
        let output = xor_with_key(input, key);
        assert_eq!(output, expected_output);
    }
}