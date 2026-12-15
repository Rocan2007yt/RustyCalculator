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
use crate::parser::ErrorCalculadora;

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
            self.ultimo_resultado = None;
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
                self.expresion = texto_plano(resultado);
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
            '(' | '|' => {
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
                let es_unario =
                    previo.is_none() || es_operador_binario(previo.unwrap()) || previo == Some('(');
                if es_unario {
                    if operador != '−' {
                        // Quitar el menos unario y cambiar el operador anterior.
                        self.expresion.pop();
                        if previo.is_some_and(es_operador_binario) {
                            self.expresion.pop();
                            self.expresion.push(operador);
                        }
                    }
                } else if operador != '−' {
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
        if self.error.is_some() {
            return;
        }
        self.preparar_para_escribir();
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
                    || matches!(ultimo, Some('+' | '−' | '-' | '×' | '÷' | '^' | '('));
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
        self.ultimo_resultado = None;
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
        let (inicio, fin) = self.rango_numero_actual()?;
        let antes: Vec<(usize, char)> = self.expresion[..inicio].char_indices().collect();
        if let Some((indice_menos, '−' | '-')) = antes.last() {
            let previo = antes.get(antes.len().saturating_sub(2)).map(|(_, c)| *c);
            let es_unario = previo.is_none()
                || previo.is_some_and(es_operador_binario)
                || previo == Some('(')
                || previo == Some('|');
            if es_unario {
                return Some((*indice_menos, fin));
            }
        }
        Some((inicio, fin))
    }

    /// Rango del último «factor» (número o grupo entre paréntesis
    /// o barras), usado por el cambio de signo.
    fn rango_ultimo_factor(&self) -> Option<(usize, usize)> {
        if let Some(rango) = self.rango_numero_actual() {
            return Some(rango);
        }
        let fin = self.expresion.len();
        let cierre = self.expresion.chars().last()?;
        let apertura = match cierre {
            ')' => '(',
            '|' => '|',
            _ => return None,
        };
        let mut profundidad = 0i32;
        for (indice, c) in self.expresion.char_indices().rev() {
            if c == cierre {
                profundidad += 1;
            } else if c == apertura {
                profundidad -= 1;
                if profundidad == 0 {
                    return Some((indice, fin));
                }
            }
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
            }
            return;
        }
        if self.expresion.is_empty() {
            self.expresion.push('−');
            return;
        }
        let Some((inicio, _fin)) = self.rango_ultimo_factor() else {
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
                    || previo == Some('|');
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
                self.expresion = format!("{}²", texto_plano(resultado));
                self.recien_calculado = false;
            }
            return;
        }
        if let Some(ultimo) = self.expresion.chars().last()
            && (ultimo.is_ascii_digit() || matches!(ultimo, ')' | '%' | '²' | 'π' | 'e' | '|'))
        {
            self.expresion.push('²');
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
                self.expresion
                    .replace_range(inicio..fin, &format!("1÷({trozo})"));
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
                self.expresion
                    .replace_range(inicio..fin, &format!("|{trozo}|"));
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
        self.expresion.push_str(base);
        self.expresion.push_str("^(");
    }

    fn pulsar_ans(&mut self) {
        self.aviso_copiado = false;
        let Some(resultado) = self.ultimo_resultado else {
            return;
        };
        self.preparar_para_escribir_sin_perder_ans();
        self.expresion.push_str(&texto_plano(resultado));
    }

    /// Como [`Self::preparar_para_escribir`], pero conserva el último
    /// resultado para poder insertarlo con el botón `Ans`.
    fn preparar_para_escribir_sin_perder_ans(&mut self) {
        if self.recien_calculado || self.error.is_some() {
            self.expresion.clear();
            self.ultima_expresion.clear();
            self.recien_calculado = false;
            self.error = None;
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
        self.texto_pantalla_grande()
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
                Event::Paste(texto) => {
                    for c in texto.chars() {
                        if !c.is_control() {
                            self.tecla_caracter(c);
                        }
                    }
                }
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
        ui.horizontal(|ui| {
            // Sin título interno: ya lo muestra la barra de la ventana
            // del sistema, y así los cuatro botones caben sin solaparse.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
                    let texto = self.resultado_para_copiar();
                    if !texto.is_empty() {
                        ctx.copy_text(texto);
                        self.aviso_copiado = true;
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
            });
        });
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
            ((alto_disponible - spacing.y * (total_filas - 1.0)) / total_filas).max(34.0);

        for (indice_fila, fila) in filas.iter().enumerate() {
            if indice_fila > 0 {
                ui.add_space(spacing.y);
            }
            let ancho_total = ui.available_width();
            let columnas = fila.len() as f32;
            let ancho_boton = ((ancho_total - spacing.x * (columnas - 1.0)) / columnas).max(34.0);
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

impl eframe::App for CalculadoraApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.procesar_teclado(ui.ctx());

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
                .default_size(220.0)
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
                self.ui_pantalla(ui);
                ui.add_space(12.0);
                self.ui_botones(ui);
            });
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
}
