use dioxus::prelude::*;
use remotedesktopx_core::{Connection, Protocol};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut connections = use_signal(Vec::<Connection>::new);
    let mut protocol = use_signal(|| Protocol::AppleScreenSharing);
    let mut name = use_signal(String::new);
    let mut host = use_signal(String::new);
    let mut port = use_signal(|| Protocol::AppleScreenSharing.default_port().to_string());
    let mut username = use_signal(String::new);
    let mut error = use_signal(|| None::<&'static str>);

    rsx! {
        document::Title { "RemoteDesktopX" }
        style { {include_str!("style.css")} }
        main {
            h1 { "RemoteDesktopX" }
            section {
                h2 { "Новое подключение" }
                form {
                    onsubmit: move |event| {
                        event.prevent_default();
                        let result = port.read().parse::<u16>()
                            .map_err(|_| "Порт должен быть от 1 до 65535.")
                            .and_then(|port| Connection::new(&name.read(), &host.read(), protocol(), port));
                        match result {
                            Ok(mut connection) => {
                                connection.username = username.read().trim().into();
                                connections.write().push(connection);
                                error.set(None);
                                name.set(String::new());
                                host.set(String::new());
                                username.set(String::new());
                            }
                            Err(message) => error.set(Some(message)),
                        }
                    },
                    label { "Протокол"
                        select {
                            value: protocol().label(),
                            onchange: move |event| {
                                if let Some(selected) = Protocol::ALL.into_iter().find(|p| p.label() == event.value()) {
                                    protocol.set(selected);
                                    port.set(selected.default_port().to_string());
                                }
                            },
                            for choice in Protocol::ALL {
                                option { value: choice.label(), {choice.label()} }
                            }
                        }
                    }
                    label { "Имя" input { value: "{name}", oninput: move |e| name.set(e.value()) } }
                    label { "Хост" input { value: "{host}", oninput: move |e| host.set(e.value()) } }
                    label { "Порт" input { inputmode: "numeric", value: "{port}", oninput: move |e| port.set(e.value()) } }
                    label { "Пользователь" input { value: "{username}", oninput: move |e| username.set(e.value()) } }
                    if let Some(message) = error() { p { role: "alert", "{message}" } }
                    button { r#type: "submit", "Добавить в список" }
                }
            }
            section {
                h2 { "Список этой сессии" }
                if connections.read().is_empty() {
                    p { "Пока нет подключений." }
                }
                ul {
                    for connection in connections.read().iter() {
                        li {
                            strong { {connection.name.clone()} }
                            span { {format!("{} · {} · порт {}", connection.protocol.label(), connection.host, connection.port)} }
                        }
                    }
                }
            }
        }
    }
}
