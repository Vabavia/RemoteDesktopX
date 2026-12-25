# RemoteDesktopX

Свободный клиент удалённого доступа на Rust для Windows, macOS, Linux, iOS и Android. Проект в начале разработки.

Сейчас можно создать профиль RDP, VNC или Apple Screen Sharing в интерфейсе Dioxus. Список хранится в памяти до закрытия окна. Сетевые подключения и сохранение паролей ещё не реализованы.

## Запуск

Нужен актуальный стабильный Rust. Для настольной сборки под Windows нужны MSVC и WebView2, под Linux — системные зависимости WebKitGTK.

```sh
cargo test -p remotedesktopx-core
cargo run -p remotedesktopx
```

- `crates/client-core` — модели подключений и SSH-профилей, проверка параметров, расчёт масштаба и тесты.
- `crates/client-ui` — форма добавления и список подключений.

## Лицензия

Исходный код RemoteDesktopX распространяется под [0BSD](LICENSE). Сторонние зависимости сохраняют собственные лицензии.
