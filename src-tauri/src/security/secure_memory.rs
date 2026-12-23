use std::fmt;

use serde::{Deserialize, Deserializer};
use zeroize::Zeroize;

/// Строка, содержащая секрет.
/// Значение не раскрывается через Debug и очищается при уничтожении.
pub(crate) struct SecretString(String);

impl SecretString {
    /// Создаём секретную строку из полученного значения.
    /// Доступ внутри crate нужен Rust Backend и тестам VaultManager.
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }

    /// Даём временный доступ к паролю только на время операции.
    pub(crate) fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        // Очищаем содержимое строки перед освобождением памяти.
        self.0.zeroize();
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Никогда не выводим реальное содержимое пароля в Debug.
        formatter.write_str("SecretString([REDACTED])")
    }
}

impl<'de> Deserialize<'de> for SecretString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Перемещаем полученную строку в SecretString,
        // чтобы при выходе из области видимости она очищалась через Drop.
        let value = String::deserialize(deserializer)?;

        Ok(Self::new(value))
    }
}

#[cfg(test)]
mod tests {
    use super::SecretString;

    #[test]
    fn debug_does_not_expose_secret() {
        let secret = SecretString::new("sensitive-password".to_owned());

        assert_eq!(format!("{secret:?}"), "SecretString([REDACTED])");
    }

    #[test]
    fn secret_exposes_value_only_through_explicit_method() {
        let secret = SecretString::new("temporary-value".to_owned());

        assert_eq!(secret.expose_secret(), "temporary-value");
    }
}
