use rand::rngs::OsRng;
use rsa::{
    Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey,
    pkcs8::{DecodePrivateKey, DecodePublicKey},
};
use std::env;
use std::fs;

fn main() {
    println!("Hello, world!");
}

fn encrypt_file(public_key: &RsaPublicKey, file_path: &str) -> bool {
    let data: Vec<u8> = fs::read(file_path).expect("Unable to read file");

    let mut rng: OsRng = OsRng;

    let encrypted_data: Vec<u8> = public_key
        .encrypt(&mut rng, Pkcs1v15Encrypt, &data)
        .expect("Failed to encrypt data");

    fs::write(file_path, encrypted_data).is_ok()
}

fn decrypt_file() {}

fn load_private_key(key_path: &str) -> RsaPrivateKey {
    let pem_data: String = fs::read_to_string(key_path).expect("Unable to read key");
    let key = RsaPrivateKey::from_pkcs8_pem(&pem_data).expect("Failed to load private key");
    return key;
}

fn load_public_key(key_path: &str) -> RsaPublicKey {
    let pem_data: String = fs::read_to_string(key_path).expect("Unable to read key");
    let key = RsaPublicKey::from_public_key_pem(&pem_data).expect("Failed to load public key");
    return key;
}

fn assert_type<T>(_value: &T) {}

#[cfg(test)]

mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_encrypt_file() {
        let mut temp_file: NamedTempFile = NamedTempFile::new().unwrap();
        write!(temp_file, "Password1234").unwrap();
        let file_path: &str = temp_file.path().to_str().unwrap();

        let key = load_public_key("src/test/test_key_public.pem");

        let enc_result = encrypt_file(&key, file_path);
        assert!(enc_result, "Encryption Failed");
    }

    #[test]
    fn test_decrypt_file() {
        let mut temp_file: NamedTempFile = NamedTempFile::new().unwrap();
        write!(temp_file, "Password1234").unwrap();
        let file_path: &str = temp_file.path().to_str().unwrap();

        let key = load_public_key("src/test/test_key_public.pem");

        let enc_result = encrypt_file(&key, file_path);
        assert!(enc_result, "Encryption Failed");
    }

    #[test]
    fn test_load_keys() {
        let private_key_path: &str = "src/test/test_key_private.pem";
        let public_key_path: &str = "src/test/test_key_public.pem";

        let private_result = load_private_key(private_key_path);
        let public_result = load_public_key(public_key_path);

        assert_type::<RsaPrivateKey>(&private_result);
        assert_type::<RsaPublicKey>(&public_result);
    }
}
