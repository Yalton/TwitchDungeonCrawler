use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{Error, SaltString};
use argon2::password_hash::rand_core::OsRng;

#[derive(Debug, Clone, Default)]
pub struct Hashing {
    argon2: Argon2<'static>,
}

impl Hashing {
    pub fn hash(&self, password: &str) -> anyhow::Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = self.argon2.hash_password(password.as_bytes(), &salt)?;
        Ok(hash.to_string())
    }

    pub fn is_match(&self, password: &str, password_hash: &str) -> anyhow::Result<bool> {
        let parsed_hash = PasswordHash::new(password_hash)?;
        let is_ok = self.argon2.verify_password(password.as_bytes(), &parsed_hash);
        if matches!(is_ok, Err(Error::Password)) {
            return Ok(false);
        }

        is_ok.map(|_| true).map_err(Into::into)
    }
}
