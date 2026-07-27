use ratatui::crossterm::terminal;
use tokio::sync::mpsc;

use crate::{app::App, nmcli::get_wifi_list};

mod app;
mod cache;
mod dev;
mod nmcli;
mod utils;

#[tokio::main]
async fn main() {
    if !nmcli::is_isntalled() {
        eprintln!("nmcli not found, make sure you have nmcli");
        std::process::exit(1);
    }

    match terminal::size() {
        Ok((columns, rows)) => {
            if columns < 61 || rows < 15 {
                eprintln!("Terminal size to small");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }

    if let Some(wifi) = get_wifi_list() {
        let (tx, rx) = mpsc::channel(32);
        let mut app = App::new(
            wifi.get_list().to_vec().clone(),
            wifi.get_security().to_vec().clone(),
            tx,
            rx,
        );
        if let Some(used_wifi) = wifi.get_used() {
            app.set_used(used_wifi.clone());
        }

        match nmcli::wifi_status() {
            Ok(e) => {
                if &e == "enabled" {
                    app.set_is_enabled(true);
                } else {
                    app.set_is_enabled(false);
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }

        app.run().await.unwrap();
    }
}
