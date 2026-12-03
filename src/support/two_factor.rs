use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

const RECOVERY_CODE_COUNT: usize = 8;

pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

/// The time step a valid code belongs to, so callers can accept each step only once.
pub fn verify(secret: &str, code: &str) -> Option<u64> {
    let now = u64::try_from(laravel::now().timestamp().as_second()).ok()?;

    totp(secret).ok()?.check(code, now)
}

pub fn qr_code_svg(secret: &str, account: &str) -> laravel::Result<String> {
    let issuer = laravel::config().app.name.replace(':', "");
    let url = Builder::new()
        .with_secret(Secret::try_from_base32(secret)?)
        .with_account_name(account)
        .with_issuer(Some(issuer))
        .build()?
        .to_url()?;

    let svg = QrCode::new(url)?
        .render::<svg::Color>()
        .min_dimensions(192, 192)
        .build();

    Ok(svg)
}

pub fn recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT)
        .map(|_| format!("{}-{}", str::random(10), str::random(10)))
        .collect()
}

fn totp(secret: &str) -> laravel::Result<Totp> {
    Ok(Builder::new().with_secret(Secret::try_from_base32(secret)?).build()?)
}
