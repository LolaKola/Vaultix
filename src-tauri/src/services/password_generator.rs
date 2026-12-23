use anyhow::{Context, Result, bail, ensure};

use crate::core::dto::{GeneratePasswordRequestDto, GeneratedPasswordDto};

const MIN_PASSWORD_LENGTH: usize = 8;
const MAX_PASSWORD_LENGTH: usize = 128;

const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{}:,.?";

// Берём индекс с помощью rejection sampling, чтобы исключить modulo bias.
fn random_index(upper_bound: usize) -> Result<usize> {
    ensure!(upper_bound > 0, "Внутренняя ошибка: пустой набор символов");

    let upper_bound =
        u64::try_from(upper_bound).context("Размер набора символов не поддерживается")?;
    let accepted_range = u64::MAX - (u64::MAX % upper_bound);

    loop {
        let mut random_bytes = [0_u8; 8];
        getrandom::fill(&mut random_bytes).map_err(|error| {
            anyhow::anyhow!("Системный генератор случайных чисел недоступен: {error}")
        })?;

        let random_value = u64::from_ne_bytes(random_bytes);
        if random_value < accepted_range {
            return Ok((random_value % upper_bound) as usize);
        }
    }
}

// Выбираем один символ только из переданной разрешённой группы.
fn random_character(characters: &[u8]) -> Result<u8> {
    let index = random_index(characters.len())?;
    characters
        .get(index)
        .copied()
        .context("Не удалось выбрать символ из набора")
}

// Перемешиваем результат алгоритмом Fisher–Yates с равномерными индексами.
fn secure_shuffle(characters: &mut [u8]) -> Result<()> {
    for index in (1..characters.len()).rev() {
        let swap_index = random_index(index + 1)?;
        characters.swap(index, swap_index);
    }

    Ok(())
}

// Создаём пароль только из системной случайности; JavaScript RNG не используется.
pub fn generate_password(request: &GeneratePasswordRequestDto) -> Result<GeneratedPasswordDto> {
    ensure!(
        (MIN_PASSWORD_LENGTH..=MAX_PASSWORD_LENGTH).contains(&request.length),
        "Длина пароля должна быть от {MIN_PASSWORD_LENGTH} до {MAX_PASSWORD_LENGTH} символов"
    );

    let mut enabled_groups: Vec<&[u8]> = Vec::with_capacity(4);
    if request.uppercase {
        enabled_groups.push(UPPERCASE);
    }
    if request.lowercase {
        enabled_groups.push(LOWERCASE);
    }
    if request.numbers {
        enabled_groups.push(NUMBERS);
    }
    if request.symbols {
        enabled_groups.push(SYMBOLS);
    }

    if enabled_groups.is_empty() {
        bail!("Выберите хотя бы одну группу символов");
    }

    ensure!(
        request.length >= enabled_groups.len(),
        "Длина пароля меньше количества обязательных групп символов"
    );

    let character_pool: Vec<u8> = enabled_groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect();

    // Сначала добавляем по символу из каждой выбранной группы.
    let mut password_bytes = Vec::with_capacity(request.length);
    for group in &enabled_groups {
        password_bytes.push(random_character(group)?);
    }

    // Заполняем оставшуюся длину из общего пула выбранных символов.
    while password_bytes.len() < request.length {
        password_bytes.push(random_character(&character_pool)?);
    }

    // Перемешивание не позволяет определить, где находились обязательные символы.
    secure_shuffle(&mut password_bytes)?;

    // Наборы состоят только из ASCII, поэтому преобразование UTF-8 безопасно.
    let password = String::from_utf8(password_bytes)
        .context("Внутренняя ошибка кодирования сгенерированного пароля")?;
    let length = password.len();

    Ok(GeneratedPasswordDto { password, length })
}

#[cfg(test)]
mod tests {
    use super::{MAX_PASSWORD_LENGTH, MIN_PASSWORD_LENGTH, SYMBOLS, generate_password};
    use crate::core::dto::GeneratePasswordRequestDto;

    fn request(length: usize) -> GeneratePasswordRequestDto {
        GeneratePasswordRequestDto {
            length,
            uppercase: true,
            lowercase: true,
            numbers: true,
            symbols: true,
        }
    }

    #[test]
    fn generated_password_has_requested_length_and_every_enabled_group() {
        let generated = generate_password(&request(48)).expect("Password generation must succeed");

        assert_eq!(generated.length, 48);
        assert_eq!(generated.password.len(), 48);
        assert!(
            generated
                .password
                .bytes()
                .any(|value| value.is_ascii_uppercase())
        );
        assert!(
            generated
                .password
                .bytes()
                .any(|value| value.is_ascii_lowercase())
        );
        assert!(
            generated
                .password
                .bytes()
                .any(|value| value.is_ascii_digit())
        );
        assert!(
            generated
                .password
                .bytes()
                .any(|value| SYMBOLS.contains(&value))
        );
    }

    #[test]
    fn generated_password_uses_only_enabled_groups() {
        let request = GeneratePasswordRequestDto {
            length: 32,
            uppercase: false,
            lowercase: false,
            numbers: true,
            symbols: false,
        };

        let generated =
            generate_password(&request).expect("Numeric-only password generation must succeed");

        assert_eq!(generated.password.len(), 32);
        assert!(
            generated
                .password
                .bytes()
                .all(|value| value.is_ascii_digit())
        );
    }

    #[test]
    fn generator_rejects_length_outside_supported_range() {
        for length in [0, MIN_PASSWORD_LENGTH - 1, MAX_PASSWORD_LENGTH + 1, 256] {
            assert!(generate_password(&request(length)).is_err());
        }
    }

    #[test]
    fn generator_rejects_empty_character_selection() {
        let request = GeneratePasswordRequestDto {
            length: 24,
            uppercase: false,
            lowercase: false,
            numbers: false,
            symbols: false,
        };

        assert!(generate_password(&request).is_err());
    }
}
