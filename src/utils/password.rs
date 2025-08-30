use bcrypt::{hash, verify, DEFAULT_COST};
use crate::error::{AppError, Result};

/// 비밀번호 해싱
pub fn hash_password(password: &str) -> Result<String> {
    let hashed = hash(password, DEFAULT_COST)?;
    Ok(hashed)
}

/// 비밀번호 검증
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let is_valid = verify(password, hash)?;
    Ok(is_valid)
}

/// 비밀번호 강도 검증
pub fn validate_password_strength(password: &str) -> Result<()> {
    if password.len() < 6 {
        return Err(AppError::Validation(
            "Password must be at least 6 characters long".to_string()
        ));
    }
    
    if password.len() > 128 {
        return Err(AppError::Validation(
            "Password must not exceed 128 characters".to_string()
        ));
    }
    
    // 기본적인 문자 포함 검증
    let has_letter = password.chars().any(|c| c.is_alphabetic());
    let has_digit = password.chars().any(|c| c.is_numeric());
    
    if !has_letter || !has_digit {
        return Err(AppError::Validation(
            "Password must contain both letters and numbers".to_string()
        ));
    }
    
    Ok(())
}