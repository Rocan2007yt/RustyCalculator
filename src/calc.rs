//! Cálculo de resultados.
//!
//! Recorre el árbol que produce [`crate::parser`] y obtiene su valor
//! numérico, comprobando los errores típicos (división entre cero, raíz
//! de un número negativo, resultados no finitos…). También incluye el
//! formato de los resultados en español (coma decimal, sin ceros
//! innecesarios y notación científica solo en extremos).

use crate::parser::{ErrorCalculadora, Expr, analizar};

/// Resultado intermedio válido: rechaza `inf` y `NaN`.
fn finito(valor: f64) -> Result<f64, ErrorCalculadora> {
    if valor.is_finite() {
        Ok(valor)
    } else {
        Err(ErrorCalculadora::ResultadoNoValido)
    }
}

/// Evalúa un árbol de sintaxis y devuelve su valor.
pub fn evaluar(expr: &Expr) -> Result<f64, ErrorCalculadora> {
    match expr {
        Expr::Numero(valor) => finito(*valor),
        Expr::Suma(izquierda, derecha) => finito(evaluar(izquierda)? + evaluar(derecha)?),
        Expr::Resta(izquierda, derecha) => finito(evaluar(izquierda)? - evaluar(derecha)?),
        Expr::Multiplicacion(izquierda, derecha) => finito(evaluar(izquierda)? * evaluar(derecha)?),
        Expr::Division(izquierda, derecha) => {
            let divisor = evaluar(derecha)?;
            if divisor == 0.0 {
                return Err(ErrorCalculadora::DivisionPorCero);
            }
            finito(evaluar(izquierda)? / divisor)
        }
        Expr::Potencia(base, exponente) => {
            let base = evaluar(base)?;
            let exponente = evaluar(exponente)?;
            if base == 0.0 && exponente < 0.0 {
                return Err(ErrorCalculadora::DivisionPorCero);
            }
            let resultado = base.powf(exponente);
            if resultado.is_nan() {
                return Err(ErrorCalculadora::PotenciaInvalida);
            }
            finito(resultado)
        }
        Expr::Negativo(valor) => finito(-evaluar(valor)?),
        Expr::Porcentaje(valor) => finito(evaluar(valor)? / 100.0),
        Expr::Cuadrado(valor) => {
            let valor = evaluar(valor)?;
            finito(valor * valor)
        }
        Expr::RaizCuadrada(valor) => {
            let valor = evaluar(valor)?;
            if valor < 0.0 {
                return Err(ErrorCalculadora::RaizDeNegativo);
            }
            finito(valor.sqrt())
        }
        Expr::ValorAbsoluto(valor) => finito(evaluar(valor)?.abs()),
    }
}

/// Analiza una expresión escrita en pantalla y la evalúa directamente.
/// Es el punto de entrada que usa la interfaz gráfica.
pub fn evaluar_expresion(texto: &str) -> Result<f64, ErrorCalculadora> {
    let expr = analizar(texto)?;
    evaluar(&expr)
}

/// Formatea un resultado en español:
/// - coma como separador decimal,
/// - sin ceros innecesarios al final,
/// - los enteros sin decimales,
/// - notación científica solo para valores extremadamente grandes
///   (≥ 10¹⁵) o pequeños (< 10⁻⁷ y distintos de cero).
pub fn formatear_resultado(valor: f64) -> String {
    if !valor.is_finite() {
        return "Error".to_owned();
    }
    if valor == 0.0 {
        return "0".to_owned();
    }
    let absoluto = valor.abs();
    if absoluto >= 1e15 || absoluto < 1e-7 {
        return formatear_cientifico(valor);
    }
    if valor.fract() == 0.0 {
        return format!("{valor:.0}");
    }
    // Unas 12 cifras significativas en total, para no mostrar la
    // «basura» binaria de los números en coma flotante (0,30000000004…).
    let digitos_enteros = if absoluto >= 1.0 {
        absoluto.log10().floor() as i32 + 1
    } else {
        0
    };
    let decimales = (12 - digitos_enteros).clamp(0, 10) as usize;
    let texto = format!("{valor:.decimales$}");
    let texto = texto.trim_end_matches('0').trim_end_matches('.');
    texto.replace('.', ",")
}

/// Formato científico en español, por ejemplo `1,234568e15`.
fn formatear_cientifico(valor: f64) -> String {
    let texto = format!("{valor:.6e}");
    let (mantisa, exponente) = texto.split_once('e').unwrap_or((&texto, "0"));
    let mantisa = mantisa
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",");
    let exponente: i32 = exponente.parse().unwrap_or(0);
    format!("{mantisa}e{exponente}")
}

/// Texto plano (sin notación científica) para seguir calculando desde
/// un resultado: usa la coma decimal y es válido para el analizador.
pub fn texto_plano(valor: f64) -> String {
    if !valor.is_finite() {
        return "0".to_owned();
    }
    if valor == 0.0 {
        return "0".to_owned();
    }
    if valor.fract() == 0.0 && valor.abs() < 9_007_199_254_740_992.0 {
        return format!("{valor:.0}");
    }
    valor.to_string().replace('.', ",")
}
