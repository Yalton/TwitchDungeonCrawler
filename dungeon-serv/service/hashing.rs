use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{Error, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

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
        let parsed_hash = PasswordHash::new(&password_hash)?;
        let result = self
            .argon2
            .verify_password(password.as_bytes(), &parsed_hash);

        let r = match self
            .argon2
            .verify_password(password.as_bytes(), &parsed_hash)
        {
            Err(Error::Password) => Ok(false),
            Ok(_) => Ok(true),

            x => x,
        }?;

        Ok(r)
    }
}
