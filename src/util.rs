use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

pub fn hash_password(password: Option<&str>) -> argon2::password_hash::Result<Option<String>> {
    let Some(password) = password else {
        return Ok(None);
    };

    let argon2 = Argon2::default();
    Ok(Some(argon2.hash_password(password.as_bytes())?.to_string()))
}

pub fn check_password(password: Option<&str>, hashed_password: Option<&str>) -> argon2::password_hash::Result<bool> {
    if password.is_none() && hashed_password.is_none() {
        return Ok(true);
    }

    let Some(password) = password else {
        return Ok(false);
    };

    let Some(hashed_password) = hashed_password else {
        return Ok(false);
    };

    let argon2 = Argon2::default();
    let hash = PasswordHash::new(hashed_password)?;
    Ok(argon2.verify_password(password.as_bytes(), &hash).is_ok())
}