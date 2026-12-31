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

/// Información de inicio opcional para diagnosticar fallos de renderizado.
/// Windows oculta la consola en release; no se envía ningún dato.
fn registro_inicio(mensaje: &str, es_error: bool) {
    use std::io::Write;
    eprintln!("{mensaje}");
    let ruta = std::env::var_os("RUSTYCALCULATOR_STARTUP_LOG").map(std::path::PathBuf::from);
    #[cfg(target_os = "windows")]
    let ruta = ruta.or_else(|| {
        if es_error {
            std::env::var_os("LOCALAPPDATA").map(|base| {
                std::path::PathBuf::from(base)
                    .join("RustyCalculator")
                    .join("startup-error.log")
            })
        } else {
            None
        }
    });
    let _ = es_error;
    if let Some(ruta) = ruta {
        if let Some(carpeta) = ruta.parent() {
            let _ = std::fs::create_dir_all(carpeta);
        }
        if let Ok(mut archivo) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(ruta)
        {
            let _ = writeln!(archivo, "{mensaje}");
        }
    }
}

fn opciones_escritorio() -> eframe::NativeOptions {
    eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([430.0, 680.0])
            .with_min_inner_size([340.0, 520.0])
            .with_title("RustyCalculator")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
                    .expect("assets/icon.png debe ser un PNG válido"),
            ),
        ..Default::default()
    }
}

/// Configuración Windows sin recursos gráficos externos: DirectX 12
/// admite el adaptador de software WARP de Windows además del hardware.
#[cfg(target_os = "windows")]
fn opciones_dx12() -> eframe::NativeOptions {
    use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};

    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    // FXC forma parte de Windows y evita depender de dxcompiler.dll.
    setup
        .instance_descriptor
        .backend_options
        .dx12
        .shader_compiler = wgpu::Dx12Compiler::Fxc;
    setup.native_adapter_selector = Some(std::sync::Arc::new(|adaptadores, superficie| {
        let adapter = adaptadores
            .iter()
            .filter(|a| superficie.is_none_or(|s| a.is_surface_supported(s)))
            // Preferir GPU real; WARP (CPU) sigue siendo una opción válida.
            .min_by_key(|a| a.get_info().device_type == wgpu::DeviceType::Cpu)
            .cloned()
            .ok_or_else(|| "No hay adaptador DirectX 12 compatible, ni WARP".to_owned())?;
        let info = adapter.get_info();
        registro_inicio(
            &format!("Adaptador DX12: {} ({:?})", info.name, info.device_type),
            false,
        );
        Ok(adapter)
    }));
    let mut opciones = opciones_escritorio();
    opciones.renderer = eframe::Renderer::Wgpu;
    opciones.wgpu_options.wgpu_setup = WgpuSetup::CreateNew(setup);
    opciones
}

fn abrir_ventana(
    opciones: eframe::NativeOptions,
    inicializada: &std::cell::Cell<bool>,
) -> eframe::Result<()> {
    registro_inicio(&format!("Renderizador: {}", opciones.renderer), false);
    eframe::run_native(
        "RustyCalculator",
        opciones,
        Box::new(|cc| {
            let app = app::CalculadoraApp::new(cc);
            inicializada.set(true);
            registro_inicio("Interfaz creada correctamente", false);
            Ok(Box::new(app))
        }),
    )
}

/// Lanza la aplicación en escritorio (Windows, Linux, macOS).
/// Al fallar el contexto OpenGL de Windows antes de crear la app,
/// prueba otro renderizador sin perder cálculos ni ocultar sus errores.
pub fn run() {
    if std::env::var_os("RUSTYCALCULATOR_STARTUP_LOG").is_some() {
        let anterior = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            registro_inicio(&format!("Error fatal: {info}"), true);
            anterior(info);
        }));
    }
    let inicializada = std::cell::Cell::new(false);
    #[cfg(target_os = "windows")]
    let solo_dx12 = std::env::var_os("RUSTYCALCULATOR_RENDERER").is_some_and(|s| s == "dx12");
    #[cfg(target_os = "windows")]
    let opciones = if solo_dx12 {
        opciones_dx12()
    } else {
        opciones_escritorio()
    };
    #[cfg(not(target_os = "windows"))]
    let opciones = opciones_escritorio();

    let resultado = abrir_ventana(opciones, &inicializada);
    #[cfg(target_os = "windows")]
    let resultado = match resultado {
        Err(error) if !inicializada.get() && !solo_dx12 => {
            registro_inicio(
                &format!("Fallo al iniciar OpenGL: {error:?}; probando DirectX 12"),
                true,
            );
            abrir_ventana(opciones_dx12(), &inicializada)
        }
        otro => otro,
    };
    if let Err(error) = resultado {
        registro_inicio(
            &format!("No se pudo iniciar la calculadora: {error:?}"),
            true,
        );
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
