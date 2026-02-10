// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::State;
use serde::{Serialize, Deserialize};

#[derive(Clone, Serialize)]
struct Message {
    author: String,
    content: String,
}

#[derive(Clone, Serialize)]
struct Channel {
    name: String,
    messages: Vec<Message>,
}

struct AppState {
    channels: Mutex<Vec<Channel>>,
}

#[tauri::command]
fn get_channels(state: State<AppState>) -> Vec<String> {
    state
        .channels
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.name.clone())
        .collect()
}

#[tauri::command]
fn get_messages(channel_name: String, state: State<AppState>) -> Vec<Message> {
    state
        .channels
        .lock()
        .unwrap()
        .iter()
        .find(|c| c.name == channel_name)
        .map(|c| c.messages.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn send_message(
    channel_name: String,
    content: String,
    state: State<AppState>,
) {
    let mut channels = state.channels.lock().unwrap();

    if let Some(channel) = channels.iter_mut().find(|c| c.name == channel_name) {
        channel.messages.push(Message {
            author: "You".into(),
            content,
        });
    }
}

fn main() {
    let channels = vec![
        Channel { name: "general".into(), messages: vec![] },
        Channel { name: "random".into(), messages: vec![] },
        Channel { name: "rust".into(), messages: vec![] },
    ];

    tauri::Builder::default()
        .manage(AppState {
            channels: Mutex::new(channels),
        })
        .invoke_handler(tauri::generate_handler![
            get_channels,
            get_messages,
            send_message
        ])
        .run(tauri::generate_context!())
        .expect("error running tauri app");
}
