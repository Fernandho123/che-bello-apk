# Che Bello — Projeto Rust + Tauri v2 (Android APK)

## 1. Pré-requisitos na sua máquina
- Rust (`rustup`)
- Tauri CLI v2:
  ```bash
  cargo install tauri-cli --version "^2.0.0"
  ```
- Android Studio instalado com **Android SDK**, **NDK** e **Java JDK 17+**
- Variáveis de ambiente configuradas (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`)
- Targets Android no Rust:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
  ```

## 2. Inicializar o projeto Android (somente na primeira vez)
Dentro da pasta do projeto:
```bash
cargo tauri android init
```

## 3. Gerar o APK
Para testar direto no celular (já assinado com chave debug, instala direto):
```bash
cargo tauri android build --apk --debug
```

O APK será gerado em:
`src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`

Para produção (requer assinatura de release na Google Play / keystore):
```bash
cargo tauri android build --apk
```
