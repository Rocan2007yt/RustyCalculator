//! Portapapeles de Android. eframe usa un portapapeles interno en esta
//! plataforma; conectar el botón con ClipboardManager permite copiar a
//! otras apps y pegar texto sin permisos especiales.
use jni::{
    JavaVM, jni_sig, jni_str,
    objects::{JObject, JString, JValue},
    refs::{Global, Reference},
};
use winit::platform::android::activity::AndroidApp;

fn servicio<'local>(
    env: &mut jni::Env<'local>,
    app: &AndroidApp,
) -> jni::errors::Result<JObject<'local>> {
    let raw = app.activity_as_ptr() as jni::sys::jobject;
    // SAFETY: android-activity owns this global reference and it remains
    // valid for the duration of our borrowed AndroidApp. Do not delete it.
    let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
    let nombre = env.new_string("clipboard")?;
    env.call_method(
        activity,
        jni_str!("getSystemService"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::Object(nombre.as_ref())],
    )?
    .l()
}

pub fn copiar(app: &AndroidApp, texto: &str) -> jni::errors::Result<()> {
    // SAFETY: the AndroidApp provides the process's live Java VM pointer.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        let clipboard = servicio(env, app)?;
        let etiqueta = env.new_string("RustyCalculator")?;
        let valor = env.new_string(texto)?;
        let clip = env
            .call_static_method(
                jni_str!("android/content/ClipData"),
                jni_str!("newPlainText"),
                jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[
                    JValue::Object(etiqueta.as_ref()),
                    JValue::Object(valor.as_ref()),
                ],
            )?
            .l()?;
        env.call_method(
            &clipboard,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    })
}

pub fn pegar(app: &AndroidApp) -> jni::errors::Result<Option<String>> {
    // SAFETY: the AndroidApp supplies the active VM and the activity lifetime.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        let clipboard = servicio(env, app)?;
        let clip = env
            .call_method(
                &clipboard,
                jni_str!("getPrimaryClip"),
                jni_sig!("()Landroid/content/ClipData;"),
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(None);
        }
        let cantidad = env
            .call_method(&clip, jni_str!("getItemCount"), jni_sig!("()I"), &[])?
            .i()?;
        if cantidad < 1 {
            return Ok(None);
        }
        let item = env
            .call_method(
                &clip,
                jni_str!("getItemAt"),
                jni_sig!("(I)Landroid/content/ClipData$Item;"),
                &[JValue::Int(0)],
            )?
            .l()?;
        // Never coerce URIs or intents to text: use only explicitly copied text.
        let texto = env
            .call_method(
                &item,
                jni_str!("getText"),
                jni_sig!("()Ljava/lang/CharSequence;"),
                &[],
            )?
            .l()?;
        if texto.is_null() {
            return Ok(None);
        }
        let texto = env
            .call_method(
                &texto,
                jni_str!("toString"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        let texto: JString = env.cast_local::<JString>(texto)?;
        #[allow(deprecated)]
        let valor = env.get_string(&texto)?.to_string();
        Ok(Some(valor))
    })
}
