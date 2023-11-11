use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{Error, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

#[derive(Debug, Clone, Default)]
pub struct Hashing {
    argon2: Argon2<'static>,
}

impl Hashing {
    pub fn create_hash(&self, password: &str) -> anyhow::Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let password = password.as_bytes();

        let hash = self.argon2.hash_password(password, &salt)?;
        Ok(hash.to_string())
    }

    pub fn is_match(&self, password: &str, password_hash: &str) -> anyhow::Result<bool> {
        let parsed_hash = PasswordHash::new(password_hash)?;
        let password = password.as_bytes();

        match self.argon2.verify_password(password, &parsed_hash) {
            Ok(_) => Ok(true),
            Err(Error::Password) => Ok(false),
            Err(x) => Err(x.into()),
        }
    }
}
