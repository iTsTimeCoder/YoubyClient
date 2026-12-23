# Youby Client

لانشر Minecraft بسيط مكتوب بـ Rust (ويندوز ولينكس).

## البناء
    cargo build --release
الملف الناتج: `target/release/youby-client` (على ويندوز `youby-client.exe`).

## البيانات
نفس مجلد نسخة Python: `%APPDATA%\.youbyclient` أو `~/.youbyclient`.

## الهيكل
- `main.rs` القوائم
- `game.rs` التثبيت والتشغيل
- `java.rs` تحميل Java
- `loaders.rs` Fabric وForge وOptiFine
- `config.rs` الإعدادات
- `ui.rs` أدوات الطرفية
