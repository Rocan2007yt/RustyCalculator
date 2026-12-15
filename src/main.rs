//! Binario de escritorio (Windows, Linux, macOS).
//!
//! En Android este `main` no se usa: el sistema carga la librería
//! `cdylib` y llama a `android_main` en `lib.rs`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    calculadora_rust::run();
}
