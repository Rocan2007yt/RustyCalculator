//! RustyCalculator: aplicación gráfica multiplataforma.
//!
//! - [`app`]: interfaz gráfica (ventana, botones, teclado, historial).
//! - [`parser`]: análisis de la expresión escrita en pantalla.
//! - [`calc`]: evaluación de resultados y formato en español.
//! - [`history`]: historial de cálculos completados.
//!
//! No necesita internet ni envía datos a ningún sitio.

#[cfg(target_os = "android")]
mod android_clipboard;

pub mod app;
pub mod calc;
pub mod history;
pub mod parser;

#[cfg(test)]
mod tests;

/// Lanza la aplicación en escritorio (Windows, Linux, macOS).
/// En Android esto no se usa: el sistema llama a `android_main`.
pub fn run() {
    let opciones = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([430.0, 680.0])
            .with_min_inner_size([340.0, 520.0])
            .with_title("RustyCalculator")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
                    .expect("assets/icon.png debe ser un PNG válido"),
            ),
        ..Default::default()
    };

    let resultado = eframe::run_native(
        "RustyCalculator",
        opciones,
        Box::new(|cc| Ok(Box::new(app::CalculadoraApp::new(cc)))),
    );

    if let Err(error) = resultado {
        eprintln!("No se pudo iniciar la calculadora: {error}");
        std::process::exit(1);
    }
}

/// Entry point de Android: lo llama el sistema (NativeActivity) al abrir
/// la app. `#[unsafe(no_mangle)]` exporta el símbolo `android_main`
/// que busca `android-activity`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let opciones = eframe::NativeOptions {
        android_app: Some(app.clone()),
        viewport: eframe::egui::ViewportBuilder::default().with_title("RustyCalculator"),
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "RustyCalculator",
        opciones,
        Box::new(move |cc| Ok(Box::new(app::CalculadoraApp::new_android(cc, app)))),
    ) {
        log::error!("No se pudo iniciar la calculadora: {error}");
    }
}
