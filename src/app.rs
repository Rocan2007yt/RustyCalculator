//! Interfaz gráfica de la calculadora.
//!
//! Contiene la ventana con la pantalla, la cuadrícula de botones
//! (normales y científicos), el panel de historial y el manejo del
//! teclado. La lógica de los botones delega el cálculo en
//! [`crate::parser`] y [`crate::calc`].

use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, Context, CornerRadius, Event, FontFamily, FontId, Key, Layout, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::calc::{evaluar_expresion, formatear_resultado, texto_plano};
use crate::history::Historial;
use crate::parser::{ErrorCalculadora, Expr, MAX_EXPRESION_BYTES, analizar};

// Acentos que se usan en ambos temas.
const VERDE_NEON: Color32 = Color32::from_rgb(52, 230, 140);
const MORADO: Color32 = Color32::from_rgb(124, 92, 240);
const ROJO_ERROR: Color32 = Color32::from_rgb(255, 107, 107);
const TEXTO_BLANCO: Color32 = Color32::from_rgb(245, 247, 255);

/// Paleta de colores de un tema (oscuro o claro).
#[derive(Debug, Clone, Copy, PartialEq)]
struct TemaColores {
    fondo: Color32,
    fondo_barra: Color32,
    fondo_pantalla: Color32,
    fondo_panel: Color32,
    texto: Color32,
    texto_suave: Color32,
    acento_texto: Color32,
    error_suave: Color32,
    numero_bg: Color32,
    numero_texto: Color32,
    cientifico_bg: Color32,
    cientifico_texto: Color32,
    borrar_bg: Color32,
    borrar_texto: Color32,
    borde_suave: Color32,
}

/// Tema oscuro: fondo casi negro con acentos verde neón y morado.
const TEMA_OSCURO: TemaColores = TemaColores {
    fondo: Color32::from_rgb(13, 14, 20),
    fondo_barra: Color32::from_rgb(18, 19, 28),
    fondo_pantalla: Color32::from_rgb(22, 24, 38),
    fondo_panel: Color32::from_rgb(17, 18, 27),
    texto: Color32::from_rgb(240, 242, 250),
    texto_suave: Color32::from_rgb(168, 175, 196),
    acento_texto: Color32::from_rgb(196, 181, 253),
    error_suave: Color32::from_rgb(255, 178, 153),
    numero_bg: Color32::from_rgb(34, 37, 55),
    numero_texto: Color32::from_rgb(240, 242, 250),
    cientifico_bg: Color32::from_rgb(48, 40, 84),
    cientifico_texto: Color32::from_rgb(196, 181, 253),
    borrar_bg: Color32::from_rgb(110, 42, 58),
    borrar_texto: Color32::from_rgb(255, 205, 190),
    borde_suave: Color32::from_rgb(120, 130, 160),
};

/// Tema claro: fondo luminoso con los mismos acentos verde y morado.
const TEMA_CLARO: TemaColores = TemaColores {
    fondo: Color32::from_rgb(243, 244, 248),
    fondo_barra: Color32::from_rgb(255, 255, 255),
    fondo_pantalla: Color32::from_rgb(235, 237, 244),
    fondo_panel: Color32::from_rgb(255, 255, 255),
    texto: Color32::from_rgb(21, 23, 38),
    texto_suave: Color32::from_rgb(95, 103, 122),
    acento_texto: Color32::from_rgb(109, 74, 220),
    error_suave: Color32::from_rgb(180, 60, 40),
    numero_bg: Color32::from_rgb(226, 229, 239),
    numero_texto: Color32::from_rgb(21, 23, 38),
    cientifico_bg: Color32::from_rgb(228, 219, 255),
    cientifico_texto: Color32::from_rgb(76, 52, 180),
    borrar_bg: Color32::from_rgb(252, 220, 227),
    borrar_texto: Color32::from_rgb(165, 38, 62),
    borde_suave: Color32::from_rgb(150, 140, 200),
};

/// Estilo visual de cada botón de la cuadrícula.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstiloBoton {
    Numero,
    Operador,
    Cientifico,
    Igual,
    Limpiar,
    Borrar,
}

/// Acción asociada a un botón (y reutilizada por el teclado).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Accion {
    Digito(char),
    Operador(char),
    Coma,
    Porcentaje,
    Igual,
    Limpiar,
    Borrar,
    Signo,
    AbreParentesis,
    CierraParentesis,
    Potencia,
    Raiz,
    Cuadrado,
    Inverso,
    Absoluto,
    Pi,
    ConstanteE,
    PotenciaE,
    DiezPotencia,
    Ans,
}

/// Estado completo de la aplicación gráfica.
#[derive(Default)]
pub struct CalculadoraApp {
    /// Expresión que se está escribiendo (símbolos de pantalla:
    /// `×`, `÷`, `−`, `,`…).
    expresion: String,
    /// Última expresión evaluada con éxito (para la línea pequeña).
    ultima_expresion: String,
    /// Resultado de la última evaluación.
    ultimo_resultado: Option<f64>,
    /// `true` justo después de pulsar `=`.
    recien_calculado: bool,
    /// Mensaje de error en español, si lo hay.
    error: Option<String>,
    mostrar_cientifico: bool,
    mostrar_historial: bool,
    /// `false` = modo oscuro (el inicial), `true` = modo claro.
    modo_claro: bool,
    historial: Historial,
    aviso_copiado: bool,
    aviso_portapapeles: Option<&'static str>,
    #[cfg(target_os = "android")]
    android_app: Option<winit::platform::android::activity::AndroidApp>,
}

impl CalculadoraApp {
    /// Crea la aplicación: carga fuentes del sistema para que todos
    /// los símbolos (`⌫`, `√`, `π`, `²`…) se vean bien y aplica el
    /// tema oscuro.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configurar_fuentes(&cc.egui_ctx);
        aplicar_visuals(&cc.egui_ctx, false);
        Self::default()
    }

    #[cfg(target_os = "android")]
    pub fn new_android(
        cc: &eframe::CreationContext<'_>,
        android_app: winit::platform::android::activity::AndroidApp,
    ) -> Self {
        Self {
            android_app: Some(android_app),
            ..Self::new(cc)
        }
    }

    /// Paleta de colores del tema actual.
    fn tema(&self) -> TemaColores {
        if self.modo_claro {
            TEMA_CLARO
        } else {
            TEMA_OSCURO
        }
    }

    /// Alterna entre el modo oscuro y el modo claro.
    fn alternar_modo(&mut self) {
        self.modo_claro = !self.modo_claro;
    }

    // -----------------------------------------------------------------
    // Lógica de botones y teclado
    // -----------------------------------------------------------------

    /// Ejecuta la acción de un botón o de una tecla.
    fn ejecutar(&mut self, accion: Accion) {
        self.aviso_portapapeles = None;
        if self.expresion.len() >= MAX_EXPRESION_BYTES
            && !matches!(accion, Accion::Limpiar | Accion::Borrar | Accion::Igual)
        {
            self.error = Some(ErrorCalculadora::ExpresionDemasiadoLarga.to_string());
            return;
        }
        match accion {
            Accion::Digito(d) => self.pulsar_digito(d),
            Accion::Operador(op) => self.pulsar_operador(op),
            Accion::Coma => self.pulsar_coma(),
            Accion::Porcentaje => self.pulsar_porcentaje(),
            Accion::Igual => self.pulsar_igual(),
            Accion::Limpiar => self.pulsar_limpiar(),
            Accion::Borrar => self.pulsar_borrar(),
            Accion::Signo => self.pulsar_signo(),
            Accion::AbreParentesis => self.pulsar_abre(),
            Accion::CierraParentesis => self.pulsar_cierra(),
            Accion::Potencia => self.pulsar_operador('^'),
            Accion::Raiz => self.pulsar_raiz(),
            Accion::Cuadrado => self.pulsar_cuadrado(),
            Accion::Inverso => self.pulsar_inverso(),
            Accion::Absoluto => self.pulsar_absoluto(),
            Accion::Pi => self.pulsar_constante("π"),
            Accion::ConstanteE => self.pulsar_constante("e"),
            Accion::PotenciaE => self.pulsar_base_potencia("e"),
            Accion::DiezPotencia => self.pulsar_base_potencia("10"),
            Accion::Ans => self.pulsar_ans(),
        }
    }

    /// Tras un resultado o un error, empezar a escribir abre una
    /// operación nueva (equivale a borrar la expresión anterior).
    fn preparar_para_escribir(&mut self) {
        if self.recien_calculado || self.error.is_some() {
            self.expresion.clear();
            self.ultima_expresion.clear();
            self.recien_calculado = false;
            self.error = None;
        }
    }

    fn pulsar_digito(&mut self, digito: char) {
        self.aviso_copiado = false;
        self.preparar_para_escribir();
        self.expresion.push(digito);
    }

    fn pulsar_constante(&mut self, texto: &str) {
        self.aviso_copiado = false;
        self.preparar_para_escribir();
        if texto == "e" && self.rango_ultimo_factor().is_some() {
            self.expresion.push('×');
        }
        self.expresion.push_str(texto);
    }

    fn pulsar_operador(&mut self, operador: char) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            // Continuar calculando desde el resultado.
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = if operador == '^' && resultado < 0.0 {
                    format!("({})", texto_plano(resultado))
                } else {
                    texto_plano(resultado)
                };
            }
            self.recien_calculado = false;
            self.ultima_expresion.clear();
            self.expresion.push(operador);
            return;
        }
        if self.expresion.is_empty() {
            if operador == '−' {
                self.expresion.push('−');
            }
            return;
        }
        let ultimo = self.expresion.chars().last().unwrap_or(' ');
        match ultimo {
            '(' => {
                if operador == '−' {
                    self.expresion.push('−');
                }
            }
            '|' if self.expresion.matches('|').count() % 2 == 1 => {
                if operador == '−' {
                    self.expresion.push('−');
                }
            }
            '+' | '×' | '÷' | '^' => {
                if operador == '−' {
                    // Permitir números negativos tras otro operador: `3×−2`.
                    self.expresion.push('−');
                } else {
                    self.expresion.pop();
                    self.expresion.push(operador);
                }
            }
            '−' | '-' => {
                let previo = self.caracter_antes_del_ultimo();
                let es_unario = previo.is_none()
                    || previo.is_some_and(es_operador_binario)
                    || previo == Some('(')
                    || (previo == Some('|') && self.expresion.matches('|').count() % 2 == 1);
                if es_unario {
                    if operador != '−' {
                        // Quitar el menos unario y cambiar el operador anterior.
                        self.expresion.pop();
                        if previo.is_some_and(es_operador_binario) {
                            self.expresion.pop();
                            self.expresion.push(operador);
                        }
                    }
                } else if operador == '−' {
                    self.expresion.push('−');
                } else {
                    self.expresion.pop();
                    self.expresion.push(operador);
                }
            }
            _ => self.expresion.push(operador),
        }
    }

    fn caracter_antes_del_ultimo(&self) -> Option<char> {
        let mut caracteres = self.expresion.chars();
        let ultimo = caracteres.next_back()?;
        let _ = ultimo;
        caracteres.next_back()
    }

    fn pulsar_coma(&mut self) {
        self.aviso_copiado = false;
        self.preparar_para_escribir();
        if self
            .expresion
            .chars()
            .last()
            .is_some_and(|c| matches!(c, 'π' | 'e' | '%' | '²' | ')'))
        {
            return;
        }
        match self.rango_numero_actual() {
            Some((inicio, fin)) => {
                let actual = &self.expresion[inicio..fin];
                if !actual.contains(',') && !actual.contains('.') {
                    self.expresion.push(',');
                }
            }
            None => {
                // Tras un operador o un paréntesis, la coma empieza `0,…`.
                let ultimo = self.expresion.chars().last();
                let tras_operador = ultimo.is_none()
                    || matches!(ultimo, Some('+' | '−' | '-' | '×' | '÷' | '^' | '('))
                    || (ultimo == Some('|') && self.expresion.matches('|').count() % 2 == 1);
                if tras_operador {
                    self.expresion.push_str("0,");
                }
            }
        }
    }

    fn pulsar_porcentaje(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = format!("{}%", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        if let Some(ultimo) = self.expresion.chars().last()
            && (ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e' | '|'))
        {
            self.expresion.push('%');
        }
    }

    fn pulsar_igual(&mut self) {
        self.aviso_copiado = false;
        if self.recien_calculado || self.error.is_some() {
            return;
        }
        if self.expresion.trim().is_empty() {
            self.error = Some(ErrorCalculadora::ExpresionVacia.to_string());
            return;
        }
        match evaluar_expresion(&self.expresion) {
            Ok(valor) => {
                self.historial.agregar(&self.expresion, valor);
                self.ultima_expresion = self.expresion.clone();
                self.ultimo_resultado = Some(valor);
                self.recien_calculado = true;
                self.error = None;
            }
            Err(error) => {
                self.error = Some(error.to_string());
            }
        }
    }

    fn pulsar_limpiar(&mut self) {
        self.aviso_copiado = false;
        self.expresion.clear();
        self.ultima_expresion.clear();
        self.recien_calculado = false;
        self.error = None;
    }

    fn pulsar_borrar(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            self.pulsar_limpiar();
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = texto_plano(resultado);
            }
            self.recien_calculado = false;
            self.ultima_expresion.clear();
        }
        self.expresion.pop();
    }

    /// Rango en bytes del número que se está escribiendo al final,
    /// incluida una posible constante, `%` o `²`.
    fn rango_numero_actual(&self) -> Option<(usize, usize)> {
        let texto = &self.expresion;
        if texto.is_empty() {
            return None;
        }
        let mut inicio: Option<usize> = None;
        for (indice, c) in texto.char_indices().rev() {
            if c.is_ascii_digit() || matches!(c, ',' | '.' | 'π' | 'e' | '%' | '²') {
                inicio = Some(indice);
            } else {
                break;
            }
        }
        inicio.map(|inicio| (inicio, texto.len()))
    }

    /// Como [`Self::rango_numero_actual`], pero incluye el signo menos
    /// cuando es unario (al principio o tras un operador): así `√`
    /// sobre `−9` produce `√(−9)` y `|x|` sobre `−7` produce `|−7|`.
    fn rango_para_envolver(&self) -> Option<(usize, usize)> {
        let (inicio, fin) = self.rango_ultimo_factor()?;
        let mut antes = self.expresion[..inicio].char_indices().rev();
        if let Some((indice_menos, '−' | '-')) = antes.next() {
            let previo = antes.next().map(|(_, c)| c);
            if previo.is_none()
                || previo.is_some_and(es_operador_binario)
                || previo == Some('(')
                || (previo == Some('|')
                    && self.expresion[..indice_menos].matches('|').count() % 2 == 1)
            {
                return Some((indice_menos, fin));
            }
        }
        Some((inicio, fin))
    }

    /// Rango del último factor completo, incluyendo grupos, raíz y postfijos.
    fn rango_ultimo_factor(&self) -> Option<(usize, usize)> {
        let fin = self.expresion.len();
        let base = self.expresion.trim_end_matches(['%', '²']);
        let cierre = base.chars().last()?;
        if cierre == ')' {
            let mut profundidad = 0;
            for (indice, c) in base.char_indices().rev() {
                if c == ')' {
                    profundidad += 1;
                } else if c == '(' {
                    profundidad -= 1;
                    if profundidad == 0 {
                        let inicio = match base[..indice].char_indices().next_back() {
                            Some((previo, '√')) => previo,
                            _ => indice,
                        };
                        return Some((inicio, fin));
                    }
                }
            }
        } else if cierre == '|' && base.matches('|').count() % 2 == 0 {
            return base.char_indices().find_map(|(inicio, c)| {
                (c == '|' && matches!(analizar(&base[inicio..]), Ok(Expr::ValorAbsoluto(_))))
                    .then_some((inicio, fin))
            });
        } else if cierre.is_ascii_digit() || matches!(cierre, 'π' | 'e' | ',' | '.') {
            return self.rango_numero_actual();
        }
        None
    }

    fn pulsar_signo(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                let negado = -resultado;
                self.ultimo_resultado = Some(negado);
                self.expresion = texto_plano(negado);
                self.ultima_expresion.clear();
            }
            return;
        }
        if self.expresion.is_empty() {
            self.expresion.push('−');
            return;
        }
        let Some((inicio, _fin)) = self.rango_ultimo_factor() else {
            // Alternar una entrada negativa que aún no contiene un número.
            if self.expresion == "−" {
                self.expresion.clear();
            }
            return;
        };
        // ¿Hay un menos unario justo delante del factor?
        let antes = self
            .expresion
            .char_indices()
            .rev()
            .find(|(indice, _)| *indice < inicio);
        let menos_unario = match antes {
            Some((indice_menos, '−' | '-')) => {
                let previo = self.expresion[..indice_menos].chars().next_back();
                let es_unario = previo.is_none()
                    || previo.is_some_and(es_operador_binario)
                    || previo == Some('(')
                    || (previo == Some('|')
                        && self.expresion[..indice_menos].matches('|').count() % 2 == 1);
                es_unario.then_some(indice_menos)
            }
            _ => None,
        };
        if let Some(indice_menos) = menos_unario {
            self.expresion.remove(indice_menos);
        } else {
            self.expresion.insert(inicio, '−');
        }
    }

    fn pulsar_abre(&mut self) {
        self.aviso_copiado = false;
        self.preparar_para_escribir();
        self.expresion.push('(');
    }

    fn pulsar_cierra(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() || self.recien_calculado {
            return;
        }
        let abiertos = self.expresion.matches('(').count();
        let cerrados = self.expresion.matches(')').count();
        if abiertos <= cerrados {
            return;
        }
        if let Some(ultimo) = self.expresion.chars().last()
            && (ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e' | '|'))
        {
            self.expresion.push(')');
        }
    }

    fn pulsar_raiz(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = format!("√({})", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        match self.rango_para_envolver() {
            Some((inicio, fin)) => {
                let trozo = self.expresion[inicio..fin].to_owned();
                self.expresion
                    .replace_range(inicio..fin, &format!("√({trozo})"));
            }
            None => self.expresion.push_str("√("),
        }
    }

    fn pulsar_cuadrado(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = if resultado < 0.0 {
                    format!("({})²", texto_plano(resultado))
                } else {
                    format!("{}²", texto_plano(resultado))
                };
                self.recien_calculado = false;
            }
            return;
        }
        if let Some(ultimo) = self.expresion.chars().last()
            && (ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e' | '|'))
        {
            if let Some((inicio, fin)) = self.rango_para_envolver()
                && self.expresion[inicio..fin].starts_with(['−', '-'])
            {
                let trozo = self.expresion[inicio..fin].to_owned();
                self.expresion
                    .replace_range(inicio..fin, &format!("({trozo})²"));
            } else {
                self.expresion.push('²');
            }
        }
    }

    fn pulsar_inverso(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = format!("1÷({})", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        match self.rango_para_envolver() {
            Some((inicio, fin)) => {
                let trozo = self.expresion[inicio..fin].to_owned();
                let inverso = if inicio == 0 {
                    format!("1÷({trozo})")
                } else {
                    format!("(1÷({trozo}))")
                };
                self.expresion.replace_range(inicio..fin, &inverso);
            }
            None => self.expresion.push_str("1÷("),
        }
    }

    fn pulsar_absoluto(&mut self) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = format!("|{}|", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        // Si ya hay una barra abierta, esta pulsación la cierra.
        if self.expresion.matches('|').count() % 2 == 1
            && let Some(ultimo) = self.expresion.chars().last()
            && (ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e'))
        {
            self.expresion.push('|');
            return;
        }
        match self.rango_para_envolver() {
            Some((inicio, fin)) => {
                let trozo = self.expresion[inicio..fin].to_owned();
                let absoluto = if trozo.contains('|') {
                    format!("|({trozo})|")
                } else {
                    format!("|{trozo}|")
                };
                self.expresion.replace_range(inicio..fin, &absoluto);
            }
            None => {
                if let Some((inicio, fin)) = self.rango_ultimo_factor() {
                    let trozo = self.expresion[inicio..fin].to_owned();
                    self.expresion
                        .replace_range(inicio..fin, &format!("|{trozo}|"));
                } else {
                    self.expresion.push('|');
                }
            }
        }
    }

    fn pulsar_base_potencia(&mut self, base: &str) {
        self.aviso_copiado = false;
        if self.error.is_some() {
            return;
        }
        if self.recien_calculado {
            if let Some(resultado) = self.ultimo_resultado {
                self.expresion = format!("{base}^({})", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        if let Some((inicio, fin)) = self.rango_para_envolver() {
            let trozo = self.expresion[inicio..fin].to_owned();
            self.expresion
                .replace_range(inicio..fin, &format!("{base}^({trozo})"));
        } else {
            self.expresion.push_str(base);
            self.expresion.push_str("^(");
        }
    }

    fn pulsar_ans(&mut self) {
        self.aviso_copiado = false;
        let Some(resultado) = self.ultimo_resultado else {
            return;
        };
        self.preparar_para_escribir();
        if self.rango_ultimo_factor().is_some() {
            self.expresion.push('×');
        }
        if resultado < 0.0 {
            self.expresion
                .push_str(&format!("({})", texto_plano(resultado)));
        } else {
            self.expresion.push_str(&texto_plano(resultado));
        }
    }

    // -----------------------------------------------------------------
    // Textos de la pantalla
    // -----------------------------------------------------------------

    fn texto_pantalla_pequena(&self) -> String {
        if self.recien_calculado {
            if self.ultima_expresion.is_empty() {
                self.expresion.clone()
            } else {
                format!("{} =", self.ultima_expresion)
            }
        } else {
            self.expresion.clone()
        }
    }

    /// Último número escrito en cualquier parte de la expresión
    /// (para mostrarlo cuando la expresión termina en un operador).
    fn ultimo_numero_en_expresion(&self) -> Option<String> {
        let mut ultimo: Option<String> = None;
        let mut actual = String::new();
        for c in self.expresion.chars() {
            if c.is_ascii_digit()
                || matches!(c, ',' | '.' | 'π' | 'e')
                || (matches!(c, '%' | '²') && !actual.is_empty())
            {
                actual.push(c);
            } else {
                if !actual.is_empty() {
                    ultimo = Some(std::mem::take(&mut actual));
                }
            }
        }
        if !actual.is_empty() {
            ultimo = Some(actual);
        }
        ultimo
    }

    fn texto_pantalla_grande(&self) -> String {
        if self.error.is_some() {
            return "Error".to_owned();
        }
        if self.recien_calculado
            && let Some(valor) = self.ultimo_resultado
        {
            return formatear_resultado(valor);
        }
        if self.expresion.is_empty() {
            return "0".to_owned();
        }
        // Vista previa: si la expresión ya es calculable, se muestra
        // su resultado; si no, el número que se está escribiendo.
        let ultimo = self.expresion.chars().last().unwrap_or(' ');
        let termina_en_valor =
            ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e' | '|');
        if termina_en_valor && let Ok(valor) = evaluar_expresion(&self.expresion) {
            return formatear_resultado(valor);
        }
        if let Some((inicio, fin)) = self.rango_numero_actual() {
            return self.expresion[inicio..fin].to_owned();
        }
        self.ultimo_numero_en_expresion()
            .unwrap_or_else(|| "0".to_owned())
    }

    fn resultado_para_copiar(&self) -> String {
        if self.error.is_some() {
            return String::new();
        }
        let valor = if self.recien_calculado {
            self.ultimo_resultado
        } else {
            evaluar_expresion(&self.expresion).ok()
        };
        valor.map(formatear_resultado).unwrap_or_default()
    }

    fn copiar_resultado(&mut self, ctx: &Context) {
        let texto = self.resultado_para_copiar();
        if texto.is_empty() {
            return;
        }
        #[cfg(not(target_os = "android"))]
        {
            ctx.copy_text(texto);
            self.aviso_copiado = true;
        }
        #[cfg(target_os = "android")]
        {
            let _ = ctx;
            self.aviso_copiado = self
                .android_app
                .as_ref()
                .is_some_and(|app| crate::android_clipboard::copiar(app, &texto).is_ok());
            self.aviso_portapapeles = if self.aviso_copiado {
                None
            } else {
                Some("No se pudo copiar")
            };
        }
    }

    fn cargar_del_historial(&mut self, expresion: &str, resultado: f64) {
        self.aviso_copiado = false;
        self.expresion = texto_plano(resultado);
        self.ultima_expresion = expresion.to_owned();
        self.ultimo_resultado = Some(resultado);
        self.recien_calculado = true;
        self.error = None;
    }

    // -----------------------------------------------------------------
    // Teclado
    // -----------------------------------------------------------------

    /// Procesa el teclado sin duplicar pulsaciones: los caracteres
    /// llegan solo como eventos `Text` (teclado principal y numérico)
    /// y las teclas de control (`Intro`, `Retroceso`, `Supr`, `Esc`)
    /// solo como eventos `Key`. Nunca se procesan ambas cosas a la vez.
    fn procesar_teclado(&mut self, ctx: &Context) {
        let eventos = ctx.input(|entrada| entrada.events.clone());
        for evento in eventos {
            match evento {
                Event::Text(texto) => {
                    for c in texto.chars() {
                        self.tecla_caracter(c);
                    }
                }
                Event::Paste(texto) => self.pegar_expresion(&texto),
                Event::Copy => self.copiar_resultado(ctx),
                Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    ..
                } => match key {
                    Key::Enter => self.ejecutar(Accion::Igual),
                    Key::Backspace => self.ejecutar(Accion::Borrar),
                    Key::Delete => self.ejecutar(Accion::Limpiar),
                    Key::Escape => self.ejecutar(Accion::Limpiar),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    /// Pegar una expresión literal: nunca convertir texto inválido en otra operación.
    fn pegar_expresion(&mut self, texto: &str) {
        self.aviso_copiado = false;
        self.aviso_portapapeles = None;
        if texto.trim().is_empty() {
            return;
        }
        if texto.len() > MAX_EXPRESION_BYTES {
            self.error = Some(ErrorCalculadora::ExpresionDemasiadoLarga.to_string());
            return;
        }
        let texto = texto.trim().replace(['\n', '\r', '\t'], " ");
        let texto = texto.replace('*', "×").replace('/', "÷");
        let candidata = if self.recien_calculado || self.error.is_some() {
            texto
        } else {
            format!("{}{texto}", self.expresion)
        };
        match analizar(&candidata) {
            Ok(_) => {
                self.preparar_para_escribir();
                self.expresion = if candidata.contains(['e', 'E']) {
                    let numero = candidata.replace(',', ".").replace('−', "-").parse::<f64>();
                    numero.map(texto_plano).unwrap_or(candidata)
                } else {
                    candidata
                };
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn tecla_caracter(&mut self, c: char) {
        match c {
            '0'..='9' => self.ejecutar(Accion::Digito(c)),
            '+' => self.ejecutar(Accion::Operador('+')),
            '-' | '−' | '–' => self.ejecutar(Accion::Operador('−')),
            '*' | '×' => self.ejecutar(Accion::Operador('×')),
            '/' | '÷' => self.ejecutar(Accion::Operador('÷')),
            '%' => self.ejecutar(Accion::Porcentaje),
            '^' => self.ejecutar(Accion::Potencia),
            '(' => self.ejecutar(Accion::AbreParentesis),
            ')' => self.ejecutar(Accion::CierraParentesis),
            ',' | '.' => self.ejecutar(Accion::Coma),
            '=' => self.ejecutar(Accion::Igual),
            'π' => self.ejecutar(Accion::Pi),
            'e' | 'E' => self.ejecutar(Accion::ConstanteE),
            '√' => self.ejecutar(Accion::Raiz),
            '|' => self.ejecutar(Accion::Absoluto),
            '²' => self.ejecutar(Accion::Cuadrado),
            _ => {}
        }
    }

    // -----------------------------------------------------------------
    // Dibujo de la interfaz
    // -----------------------------------------------------------------

    fn ajustar_tamano_ventana(&self, ctx: &Context) {
        // En Android la ventana la gestiona el sistema a pantalla
        // completa: forzar un tamaño no tiene sentido ni efecto útil.
        #[cfg(not(target_os = "android"))]
        {
            let ancho = if self.mostrar_historial { 660.0 } else { 430.0 };
            let alto = if self.mostrar_cientifico {
                790.0
            } else {
                680.0
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(ancho, alto)));
        }
        #[cfg(target_os = "android")]
        let _ = ctx;
    }

    fn ui_barra_superior(&mut self, ui: &mut Ui) {
        let tema = self.tema();
        ui.horizontal_wrapped(|ui| {
            // Sin título interno: ya lo muestra la barra de la ventana
            // del sistema, y así los cuatro botones caben sin solaparse.
            ui.with_layout(
                Layout::right_to_left(Align::Center).with_main_wrap(true),
                |ui| {
                    let ctx = ui.ctx().clone();

                    // Botón de ajustes (⚙): cambia entre modo oscuro y claro.
                    let texto_ajustes = if self.modo_claro {
                        "Cambiar a modo oscuro"
                    } else {
                        "Cambiar a modo claro"
                    };
                    let respuesta = ui.add(
                        egui::Button::new(RichText::new("⚙").size(18.0).color(tema.texto))
                            .fill(tema.fondo_pantalla)
                            .min_size(egui::vec2(40.0, 34.0))
                            .corner_radius(10.0),
                    );
                    let respuesta = respuesta.on_hover_text(texto_ajustes);
                    if respuesta.clicked() {
                        respuesta.surrender_focus();
                        self.alternar_modo();
                        aplicar_visuals(&ctx, self.modo_claro);
                        // Repintar ya para que ningún panel se quede con la paleta anterior.
                        ctx.request_repaint();
                    }

                    let texto_copiar = if self.aviso_copiado {
                        "¡Copiado!"
                    } else if ui.available_width() < 280.0 {
                        "Copiar"
                    } else {
                        "Copiar resultado"
                    };
                    let respuesta = ui.add(
                        egui::Button::new(RichText::new(texto_copiar).size(14.0).color(tema.texto))
                            .fill(tema.fondo_pantalla)
                            .min_size(egui::vec2(0.0, 34.0))
                            .corner_radius(10.0),
                    );
                    if respuesta.clicked() {
                        respuesta.surrender_focus();
                        self.copiar_resultado(&ctx);
                    }

                    #[cfg(target_os = "android")]
                    {
                        let respuesta = ui.add(
                            egui::Button::new(RichText::new("Pegar").size(14.0).color(tema.texto))
                                .fill(tema.fondo_pantalla)
                                .min_size(egui::vec2(0.0, 34.0))
                                .corner_radius(10.0),
                        );
                        if respuesta.clicked() {
                            respuesta.surrender_focus();
                            let texto = self
                                .android_app
                                .as_ref()
                                .and_then(|app| crate::android_clipboard::pegar(app).ok())
                                .flatten();
                            if let Some(texto) = texto {
                                self.pegar_expresion(&texto);
                            } else {
                                self.aviso_portapapeles = Some("No hay texto para pegar");
                            }
                        }
                    }

                    let relleno_historial = if self.mostrar_historial {
                        MORADO
                    } else {
                        tema.fondo_pantalla
                    };
                    let respuesta = ui.add(
                        egui::Button::new(RichText::new("Historial").size(14.0).color(tema.texto))
                            .fill(relleno_historial)
                            .min_size(egui::vec2(0.0, 34.0))
                            .corner_radius(10.0),
                    );
                    if respuesta.clicked() {
                        respuesta.surrender_focus();
                        self.mostrar_historial = !self.mostrar_historial;
                        self.ajustar_tamano_ventana(&ctx);
                    }

                    let relleno_cientifico = if self.mostrar_cientifico {
                        MORADO
                    } else {
                        tema.fondo_pantalla
                    };
                    let respuesta = ui.add(
                        egui::Button::new(RichText::new("Científico").size(14.0).color(tema.texto))
                            .fill(relleno_cientifico)
                            .min_size(egui::vec2(0.0, 34.0))
                            .corner_radius(10.0),
                    );
                    if respuesta.clicked() {
                        respuesta.surrender_focus();
                        self.mostrar_cientifico = !self.mostrar_cientifico;
                        self.ajustar_tamano_ventana(&ctx);
                    }
                },
            );
        });
        if let Some(aviso) = self.aviso_portapapeles {
            ui.label(RichText::new(aviso).size(12.0).color(tema.error_suave));
        }
    }

    fn ui_historial(&mut self, ui: &mut Ui) {
        let tema = self.tema();
        ui.label(
            RichText::new("Historial")
                .strong()
                .size(18.0)
                .color(tema.acento_texto),
        );
        ui.add_space(6.0);
        ui.separator();

        if self.historial.esta_vacio() {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Todavía no hay cálculos.\nLos resultados aparecerán aquí.")
                    .size(14.0)
                    .color(tema.texto_suave),
            );
        } else {
            let entradas = self.historial.entradas().to_vec();
            ScrollArea::vertical()
                .max_height((ui.available_height() - 58.0).max(48.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entrada in entradas.iter().rev() {
                        let texto = format!("{}\n= {}", entrada.expresion, entrada.texto_resultado);
                        let respuesta = ui.add(
                            egui::Button::new(RichText::new(texto).size(14.0).color(tema.texto))
                                .fill(tema.fondo_pantalla)
                                .min_size(egui::vec2(ui.available_width(), 52.0))
                                .corner_radius(12.0),
                        );
                        if respuesta.clicked() {
                            respuesta.surrender_focus();
                            self.cargar_del_historial(&entrada.expresion, entrada.resultado);
                        }
                        ui.add_space(6.0);
                    }
                });

            ui.add_space(8.0);
            let respuesta = ui.add(
                egui::Button::new(
                    RichText::new("Borrar historial")
                        .size(14.0)
                        .color(Color32::from_rgb(255, 220, 220)),
                )
                .fill(Color32::from_rgb(150, 48, 64))
                .min_size(egui::vec2(ui.available_width(), 38.0))
                .corner_radius(12.0),
            );
            if respuesta.clicked() {
                respuesta.surrender_focus();
                self.historial.borrar_todo();
            }
        }
    }

    fn ui_pantalla(&self, ui: &mut Ui) {
        let tema = self.tema();
        let alto = if self.error.is_some() { 150.0 } else { 122.0 };
        egui::Frame::new()
            .fill(tema.fondo_pantalla)
            .corner_radius(18.0)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_height(alto);

                // En pantallas estrechas (móvil) el texto se escala para
                // que no se salga de la pantalla de la calculadora.
                let factor = (ui.available_width() / 400.0).clamp(0.6, 1.0);

                let pequena = self.texto_pantalla_pequena();
                let tamano_pequena = (if pequena.chars().count() > 34 {
                    12.0
                } else {
                    15.0
                }) * factor;
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.label(
                        RichText::new(if pequena.is_empty() {
                            " ".to_owned()
                        } else {
                            pequena
                        })
                        .size(tamano_pequena)
                        .color(tema.texto_suave),
                    );
                });

                ui.add_space(4.0);
                let grande = self.texto_pantalla_grande();
                let longitud = grande.chars().count();
                let tamano_grande = (if longitud <= 9 {
                    44.0
                } else if longitud <= 14 {
                    36.0
                } else if longitud <= 20 {
                    28.0
                } else {
                    22.0
                }) * factor;
                let color_grande = if self.error.is_some() {
                    ROJO_ERROR
                } else {
                    tema.texto
                };
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.label(
                        RichText::new(grande)
                            .strong()
                            .size(tamano_grande)
                            .color(color_grande),
                    );
                });

                if let Some(mensaje) = &self.error {
                    ui.add_space(4.0);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        ui.label(
                            RichText::new(mensaje.clone())
                                .size(13.0)
                                .color(tema.error_suave),
                        );
                    });
                }
            });
    }

    fn filas_botones(&self) -> Vec<Vec<(&'static str, Accion, EstiloBoton)>> {
        let mut filas: Vec<Vec<(&'static str, Accion, EstiloBoton)>> = Vec::new();
        if self.mostrar_cientifico {
            use Accion as A;
            use EstiloBoton as E;
            filas.push(vec![
                ("(", A::AbreParentesis, E::Cientifico),
                (")", A::CierraParentesis, E::Cientifico),
                ("x^y", A::Potencia, E::Cientifico),
                ("√", A::Raiz, E::Cientifico),
            ]);
            filas.push(vec![
                ("x²", A::Cuadrado, E::Cientifico),
                ("1/x", A::Inverso, E::Cientifico),
                ("|x|", A::Absoluto, E::Cientifico),
                ("π", A::Pi, E::Cientifico),
            ]);
            filas.push(vec![
                ("e", A::ConstanteE, E::Cientifico),
                ("e^x", A::PotenciaE, E::Cientifico),
                ("10^x", A::DiezPotencia, E::Cientifico),
                ("Ans", A::Ans, E::Cientifico),
            ]);
        }
        use Accion as A;
        use EstiloBoton as E;
        filas.push(vec![
            ("C", A::Limpiar, E::Limpiar),
            ("⌫", A::Borrar, E::Borrar),
            ("%", A::Porcentaje, E::Operador),
            ("÷", A::Operador('÷'), E::Operador),
        ]);
        filas.push(vec![
            ("7", A::Digito('7'), E::Numero),
            ("8", A::Digito('8'), E::Numero),
            ("9", A::Digito('9'), E::Numero),
            ("×", A::Operador('×'), E::Operador),
        ]);
        filas.push(vec![
            ("4", A::Digito('4'), E::Numero),
            ("5", A::Digito('5'), E::Numero),
            ("6", A::Digito('6'), E::Numero),
            ("−", A::Operador('−'), E::Operador),
        ]);
        filas.push(vec![
            ("1", A::Digito('1'), E::Numero),
            ("2", A::Digito('2'), E::Numero),
            ("3", A::Digito('3'), E::Numero),
            ("+", A::Operador('+'), E::Operador),
        ]);
        filas.push(vec![
            ("±", A::Signo, E::Operador),
            ("0", A::Digito('0'), E::Numero),
            (",", A::Coma, E::Numero),
            ("=", A::Igual, E::Igual),
        ]);
        filas
    }

    fn ui_botones(&mut self, ui: &mut Ui) {
        let filas = self.filas_botones();
        let spacing = ui.spacing().item_spacing;
        let total_filas = filas.len() as f32;
        let alto_disponible = ui.available_height();
        let alto_fila =
            ((alto_disponible - spacing.y * (total_filas - 1.0)) / total_filas).max(38.0);

        for fila in &filas {
            let ancho_total = ui.available_width();
            let columnas = fila.len() as f32;
            let ancho_boton = ((ancho_total - spacing.x * (columnas - 1.0)) / columnas).max(1.0);
            let tamano = egui::vec2(ancho_boton, alto_fila);

            let mut pulsado: Option<Accion> = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing.x;
                for (etiqueta, accion, estilo) in fila.iter() {
                    if boton_personalizado(ui, etiqueta, *estilo, tamano, self.tema()) {
                        pulsado = Some(*accion);
                    }
                }
            });
            if let Some(accion) = pulsado {
                self.ejecutar(accion);
            }
        }
    }
}

impl CalculadoraApp {
    fn dibujar(&mut self, ui: &mut Ui) {
        if ui.ctx().current_pass_index() == 0 {
            self.procesar_teclado(ui.ctx());
        }

        // Pantalla estrecha (móvil): el historial no puede ser un panel
        // lateral de 205 px, así que va debajo de la calculadora.
        let compacto = ui.available_size().x < 520.0;

        // En Android la barra de estado del sistema se superpone a la
        // ventana; se reserva un hueco arriba para que no tape la
        // barra superior de la app.
        #[cfg(target_os = "android")]
        egui::Panel::top("espacio_barra_estado")
            .frame(egui::Frame::NONE.fill(self.tema().fondo_barra))
            .show(ui, |ui| {
                ui.set_height(24.0);
            });

        egui::Panel::top("barra_superior")
            .frame(
                egui::Frame::NONE
                    .fill(self.tema().fondo_barra)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ui, |ui| {
                self.ui_barra_superior(ui);
            });

        if self.mostrar_historial && !compacto {
            egui::Panel::right("panel_historial")
                .frame(
                    egui::Frame::NONE
                        .fill(self.tema().fondo_panel)
                        .inner_margin(egui::Margin::same(12)),
                )
                .default_size(205.0)
                .show(ui, |ui| {
                    self.ui_historial(ui);
                });
        }

        if self.mostrar_historial && compacto {
            egui::Panel::bottom("panel_historial_inferior")
                .frame(
                    egui::Frame::NONE
                        .fill(self.tema().fondo_panel)
                        .inner_margin(egui::Margin::same(12)),
                )
                .default_size((ui.available_size().y * 0.30).clamp(110.0, 220.0))
                .show(ui, |ui| {
                    self.ui_historial(ui);
                });
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(self.tema().fondo)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.ui_pantalla(ui);
                        ui.add_space(12.0);
                        self.ui_botones(ui);
                    });
            });
    }
}

impl eframe::App for CalculadoraApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.dibujar(ui);
    }
}

/// `true` si el carácter es un operador binario en la pantalla.
fn es_operador_binario(c: char) -> bool {
    matches!(c, '+' | '−' | '-' | '×' | '÷' | '^')
}

/// Aclara u oscurece un color mezclándolo con blanco o negro.
/// `cantidad` entre 0 y 1.
fn mezclar(color: Color32, destino: Color32, cantidad: f32) -> Color32 {
    let cantidad = cantidad.clamp(0.0, 1.0);
    let mezclar_canal = |a: u8, b: u8| -> u8 {
        let valor = a as f32 * (1.0 - cantidad) + b as f32 * cantidad;
        valor.round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(
        mezclar_canal(color.r(), destino.r()),
        mezclar_canal(color.g(), destino.g()),
        mezclar_canal(color.b(), destino.b()),
    )
}

/// Botón dibujado a mano alzada: tamaño exacto (no se deforma al
/// redimensionar), esquinas redondeadas y efectos al pasar el ratón
/// por encima y al pulsarlo. No captura el foco del teclado, así la
/// tecla Intro nunca puede disparar dos veces el mismo botón.
fn boton_personalizado(
    ui: &mut Ui,
    etiqueta: &str,
    estilo: EstiloBoton,
    tamano: Vec2,
    tema: TemaColores,
) -> bool {
    let (rect, respuesta) = ui.allocate_exact_size(tamano, Sense::click());
    let hovered = respuesta.hovered();
    let presionado = respuesta.is_pointer_button_down_on();

    let (mut relleno, color_texto) = match estilo {
        EstiloBoton::Numero => (tema.numero_bg, tema.numero_texto),
        EstiloBoton::Operador => (MORADO, TEXTO_BLANCO),
        EstiloBoton::Cientifico => (tema.cientifico_bg, tema.cientifico_texto),
        EstiloBoton::Igual => (VERDE_NEON, Color32::from_rgb(6, 32, 18)),
        EstiloBoton::Limpiar => (
            Color32::from_rgb(196, 52, 72),
            Color32::from_rgb(255, 240, 240),
        ),
        EstiloBoton::Borrar => (tema.borrar_bg, tema.borrar_texto),
    };

    if presionado {
        relleno = mezclar(relleno, Color32::BLACK, 0.28);
    } else if hovered {
        relleno = mezclar(relleno, Color32::WHITE, 0.16);
    }

    // Al pulsar, el botón se encoge ligeramente (efecto de pulsación).
    let rect_dibujo = if presionado { rect.shrink(1.5) } else { rect };
    let radio = CornerRadius::same(14);
    ui.painter().rect_filled(rect_dibujo, radio, relleno);

    if hovered {
        let color_borde = match estilo {
            EstiloBoton::Igual => VERDE_NEON,
            EstiloBoton::Operador | EstiloBoton::Cientifico => tema.acento_texto,
            _ => tema.borde_suave,
        };
        let grosor = if estilo == EstiloBoton::Igual {
            2.5
        } else {
            1.5
        };
        ui.painter().rect_stroke(
            rect_dibujo,
            radio,
            Stroke::new(grosor, color_borde),
            egui::StrokeKind::Inside,
        );
    }

    let tamano_fuente = if tamano.y < 46.0 {
        15.0
    } else if etiqueta.chars().count() > 2 {
        17.0
    } else {
        21.0
    };
    let fuente = FontId::proportional(tamano_fuente);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        etiqueta,
        fuente,
        color_texto,
    );

    respuesta.clicked()
}

/// Aplica los colores base de egui para el tema elegido
/// (`modo_claro = true` → tema claro, `false` → tema oscuro).
fn aplicar_visuals(ctx: &Context, modo_claro: bool) {
    let tema = if modo_claro { TEMA_CLARO } else { TEMA_OSCURO };
    let mut visuales = if modo_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuales.panel_fill = tema.fondo;
    visuales.window_fill = tema.fondo_panel;
    visuales.override_text_color = Some(tema.texto);
    ctx.set_visuals(visuales);
}

/// Añade DejaVu Sans (empaquetada, licencia libre en
/// `assets/fonts/LICENSE-DejaVu.txt`) como respaldo de glifos en todas
/// las plataformas: si la fuente principal no tiene un símbolo (`⌫`,
/// `⚙`, `√`, `π`, `²`…), egui busca en las siguientes de la cadena.
/// Antes se leían fuentes de `C:\Windows\Fonts\...`, que en Linux,
/// macOS y Android no existen.
fn configurar_fuentes(ctx: &Context) {
    let mut definiciones = egui::FontDefinitions::default();
    definiciones.font_data.insert(
        "DejaVu Sans".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/DejaVuSans.ttf"
        ))),
    );
    for familia in [FontFamily::Proportional, FontFamily::Monospace] {
        if let Some(lista) = definiciones.families.get_mut(&familia)
            && !lista.iter().any(|existente| existente == "DejaVu Sans")
        {
            lista.push("DejaVu Sans".to_owned());
        }
    }
    ctx.set_fonts(definiciones);
}

#[cfg(test)]
mod pruebas {
    use super::{Accion, CalculadoraApp};
    use crate::calc::evaluar_expresion;

    fn escribir(app: &mut CalculadoraApp, texto: &str) {
        for c in texto.chars() {
            match c {
                '0'..='9' => app.ejecutar(Accion::Digito(c)),
                '+' => app.ejecutar(Accion::Operador('+')),
                '-' => app.ejecutar(Accion::Operador('−')),
                '×' => app.ejecutar(Accion::Operador('×')),
                '÷' => app.ejecutar(Accion::Operador('÷')),
                ',' => app.ejecutar(Accion::Coma),
                _ => {}
            }
        }
    }

    #[test]
    fn tras_igual_un_operador_continua_y_un_numero_empieza_de_nuevo() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "2+3");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "5");

        app.ejecutar(Accion::Operador('×'));
        escribir(&mut app, "4");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "20");

        app.ejecutar(Accion::Digito('7'));
        assert_eq!(app.expresion, "7");
    }

    #[test]
    fn signo_borrar_y_limpiar() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "5");
        app.ejecutar(Accion::Signo);
        assert_eq!(app.expresion, "−5");
        app.ejecutar(Accion::Signo);
        assert_eq!(app.expresion, "5");

        app.ejecutar(Accion::Borrar);
        assert_eq!(app.expresion, "");

        escribir(&mut app, "12+3");
        app.ejecutar(Accion::Limpiar);
        assert_eq!(app.expresion, "");
        assert!(app.error.is_none());
    }

    #[test]
    fn funciones_cientificas_sobre_el_numero_actual() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "9");
        app.ejecutar(Accion::Raiz);
        assert_eq!(app.expresion, "√(9)");
        assert_eq!(evaluar_expresion(&app.expresion), Ok(3.0));

        let mut app = CalculadoraApp::default();
        escribir(&mut app, "5");
        app.ejecutar(Accion::Inverso);
        assert_eq!(app.expresion, "1÷(5)");
        assert_eq!(evaluar_expresion(&app.expresion), Ok(0.2));

        let mut app = CalculadoraApp::default();
        escribir(&mut app, "7");
        app.ejecutar(Accion::Signo);
        app.ejecutar(Accion::Absoluto);
        assert_eq!(app.expresion, "|−7|");
        assert_eq!(evaluar_expresion(&app.expresion), Ok(7.0));
    }

    #[test]
    fn alternar_entre_modo_oscuro_y_claro() {
        let mut app = CalculadoraApp::default();
        assert!(!app.modo_claro);
        let tema_oscuro = app.tema();

        app.alternar_modo();
        assert!(app.modo_claro);
        assert_ne!(app.tema(), tema_oscuro);
        assert_eq!(app.tema(), super::TEMA_CLARO);

        app.alternar_modo();
        assert!(!app.modo_claro);
        assert_eq!(app.tema(), tema_oscuro);
    }

    #[test]
    fn el_error_no_cierra_la_aplicacion_y_permite_seguir() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "1÷0");
        app.ejecutar(Accion::Igual);
        assert!(app.error.is_some());
        assert_eq!(app.texto_pantalla_grande(), "Error");

        app.ejecutar(Accion::Digito('2'));
        assert!(app.error.is_none());
        assert_eq!(app.expresion, "2");
    }

    #[test]
    fn ans_conserva_el_ultimo_resultado_y_no_concatena() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "2+3");
        app.ejecutar(Accion::Igual);
        app.ejecutar(Accion::Limpiar);
        escribir(&mut app, "2+");
        app.ejecutar(Accion::Ans);
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "7");

        escribir(&mut app, "3");
        app.ejecutar(Accion::Ans);
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "21");
    }

    #[test]
    fn operaciones_sobre_resultados_negativos_y_factores() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "-3");
        app.ejecutar(Accion::Igual);
        app.ejecutar(Accion::Cuadrado);
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "9");
        app.ejecutar(Accion::Limpiar);
        escribir(&mut app, "-3");
        app.ejecutar(Accion::Igual);
        app.ejecutar(Accion::Potencia);
        escribir(&mut app, "2");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "9");
        escribir(&mut app, "8÷2");
        app.ejecutar(Accion::Inverso);
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "16");
        escribir(&mut app, "2");
        app.ejecutar(Accion::DiezPotencia);
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "100");
    }

    #[test]
    fn dos_signos_menos_y_valor_absoluto_cerrado() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "10--3");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "13");
        app.ejecutar(Accion::Limpiar);
        escribir(&mut app, "-7");
        app.ejecutar(Accion::Absoluto);
        escribir(&mut app, "+2");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "9");
    }

    #[test]
    fn recuperacion_decimal_y_portapapeles_literal() {
        let mut app = CalculadoraApp::default();
        escribir(&mut app, "1÷0");
        app.ejecutar(Accion::Igual);
        escribir(&mut app, ",5+2");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.texto_pantalla_grande(), "2,5");
        app.pegar_expresion("1,5e-8");
        app.ejecutar(Accion::Igual);
        assert_eq!(app.resultado_para_copiar(), "1,5e-8");
        app.pegar_expresion("12abc3");
        assert!(app.error.is_some());
        assert_eq!(app.resultado_para_copiar(), "");
        escribir(&mut app, "2+");
        assert_eq!(app.resultado_para_copiar(), "");
    }

    use eframe::egui::{
        self, Context, Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2,
    };

    fn cuadro(
        app: &mut CalculadoraApp,
        ctx: &Context,
        tamano: Vec2,
        eventos: Vec<Event>,
    ) -> FullOutput {
        let mut salida = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, tamano)),
                events: eventos,
                focused: true,
                ..Default::default()
            },
            |ui| app.dibujar(ui),
        );
        salida.textures_delta.clear();
        salida
    }

    fn centro_texto(output: &FullOutput, texto: &str) -> Option<Pos2> {
        fn buscar(shape: &egui::Shape, texto: &str, clip: Rect) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == texto => {
                    let centro = t.visual_bounding_rect().center();
                    clip.contains(centro).then_some(centro)
                }
                egui::Shape::Vec(shapes) => {
                    shapes.iter().rev().find_map(|s| buscar(s, texto, clip))
                }
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .rev()
            .find_map(|s| buscar(&s.shape, texto, s.clip_rect))
    }

    fn clicar(app: &mut CalculadoraApp, ctx: &Context, tamano: Vec2, texto: &str) -> FullOutput {
        let output = cuadro(app, ctx, tamano, vec![]);
        let pos =
            centro_texto(&output, texto).unwrap_or_else(|| panic!("No está visible: {texto}"));
        let _ = cuadro(app, ctx, tamano, vec![Event::PointerMoved(pos)]);
        let _ = cuadro(
            app,
            ctx,
            tamano,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
        );
        cuadro(
            app,
            ctx,
            tamano,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        )
    }

    #[test]
    fn interfaz_real_teclado_ratón_historial_y_copia() {
        let ctx = Context::default();
        super::configurar_fuentes(&ctx);
        let mut app = CalculadoraApp::default();
        let tamano = egui::vec2(430.0, 680.0);
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("2+3×4=".into())]);
        assert_eq!(app.texto_pantalla_grande(), "14");
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("(2+3)×4=".into())]);
        assert_eq!(app.texto_pantalla_grande(), "20");
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("1,5+2=".into())]);
        assert_eq!(app.texto_pantalla_grande(), "3,5");
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("1÷0=".into())]);
        assert!(app.error.is_some());
        for tecla in ["2", "+", "3", "="] {
            let _ = clicar(&mut app, &ctx, tamano, tecla);
        }
        assert_eq!(app.texto_pantalla_grande(), "5");
        let salida = clicar(&mut app, &ctx, tamano, "Copiar resultado");
        assert!(
            salida
                .platform_output
                .commands
                .contains(&egui::OutputCommand::CopyText("5".into()))
        );
        let _ = clicar(&mut app, &ctx, tamano, "Historial");
        assert!(app.mostrar_historial);
        let grande = egui::vec2(660.0, 680.0);
        let _ = clicar(&mut app, &ctx, grande, "2+3×4\n= 14");
        assert_eq!(app.texto_pantalla_grande(), "14");
        let _ = clicar(&mut app, &ctx, grande, "Borrar historial");
        assert!(app.historial.esta_vacio());
    }

    #[test]
    fn interfaz_estrecha_con_historial_y_cientifico() {
        let ctx = Context::default();
        super::configurar_fuentes(&ctx);
        let mut app = CalculadoraApp::default();
        let tamano = egui::vec2(300.0, 540.0);
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("1+2=".into())]);
        let _ = clicar(&mut app, &ctx, tamano, "Científico");
        assert!(app.mostrar_cientifico);
        let _ = clicar(&mut app, &ctx, tamano, "Historial");
        assert!(app.mostrar_historial);
        let salida = cuadro(&mut app, &ctx, tamano, vec![]);
        assert!(centro_texto(&salida, "Borrar historial").is_some());
        // Desplazar el teclado científico hasta que el botón = sea accesible.
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::Text("2+2".into())]);
        let pos = egui::pos2(150.0, 250.0);
        let _ = cuadro(&mut app, &ctx, tamano, vec![Event::PointerMoved(pos)]);
        let mut visible = false;
        for _ in 0..15 {
            let salida = cuadro(
                &mut app,
                &ctx,
                tamano,
                vec![Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -180.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Modifiers::NONE,
                }],
            );
            if centro_texto(&salida, "=").is_some() {
                visible = true;
                break;
            }
        }
        assert!(visible, "El botón igual no se alcanza al desplazar");
        let _ = clicar(&mut app, &ctx, tamano, "=");
        assert!(app.recien_calculado);
        assert_eq!(app.texto_pantalla_grande(), "4");
    }
}
