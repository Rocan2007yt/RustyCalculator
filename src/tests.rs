//! Tests unitarios del analizador y del cálculo.

use crate::calc::{evaluar_expresion, formatear_resultado, texto_plano};
use crate::parser::ErrorCalculadora;

fn valor(texto: &str) -> f64 {
    evaluar_expresion(texto).expect("la expresión debería ser válida")
}

fn error(texto: &str) -> ErrorCalculadora {
    evaluar_expresion(texto).expect_err("la expresión debería dar error")
}

#[test]
fn operaciones_basicas() {
    assert_eq!(valor("2+3"), 5.0);
    assert_eq!(valor("9−4"), 5.0);
    assert_eq!(valor("6×7"), 42.0);
    assert_eq!(valor("20÷4"), 5.0);
    assert_eq!(valor("2+3×4"), 14.0);
}

#[test]
fn prioridad_de_operadores() {
    assert_eq!(valor("2+3×4"), 14.0);
    assert_eq!(valor("10−2×3"), 4.0);
    assert_eq!(valor("2×3+4×5"), 26.0);
    assert_eq!(valor("1+8÷4"), 3.0);
}

#[test]
fn parentesis() {
    assert_eq!(valor("(2+3)×4"), 20.0);
    assert_eq!(valor("((2+1)×(3+1))"), 12.0);
    assert_eq!(valor("2×(3+4)"), 14.0);
}

#[test]
fn potencias_asociativas_por_la_derecha() {
    assert_eq!(valor("2^3"), 8.0);
    assert_eq!(valor("2^3^2"), 512.0);
    assert_eq!(valor("2^-2"), 0.25);
    assert_eq!(valor("3²"), 9.0);
    assert_eq!(valor("(1+1)²"), 4.0);
}

#[test]
fn porcentajes() {
    assert_eq!(valor("50%"), 0.5);
    assert_eq!(valor("200×10%"), 20.0);
    assert_eq!(valor("100+10%"), 100.1);
}

#[test]
fn numeros_negativos_y_decimales() {
    assert_eq!(valor("-3,5×-2"), 7.0);
    assert_eq!(valor("1,5+2,25"), 3.75);
    assert_eq!(valor("-5+2"), -3.0);
    assert_eq!(valor("10−−3"), 13.0);
    assert_eq!(valor(",5×2"), 1.0);
    assert_eq!(valor("0,1+0,2"), 0.30000000000000004);
}

#[test]
fn raiz_cuadrado_inverso_y_valor_absoluto() {
    assert_eq!(valor("√(9)"), 3.0);
    assert_eq!(valor("√9"), 3.0);
    assert_eq!(valor("4²"), 16.0);
    assert_eq!(valor("1÷(4)"), 0.25);
    assert_eq!(valor("|-7|"), 7.0);
    assert_eq!(valor("|3−10|"), 7.0);
}

#[test]
fn constantes_pi_y_e() {
    assert_eq!(valor("π"), std::f64::consts::PI);
    assert_eq!(valor("e"), std::f64::consts::E);
    assert!((valor("2π") - 2.0 * std::f64::consts::PI).abs() < 1e-12);
    assert!((valor("e^2") - std::f64::consts::E.powi(2)).abs() < 1e-12);
}

#[test]
fn division_entre_cero() {
    assert_eq!(error("5÷0"), ErrorCalculadora::DivisionPorCero);
    assert_eq!(error("5÷(3−3)"), ErrorCalculadora::DivisionPorCero);
}

#[test]
fn raiz_de_numero_negativo() {
    assert_eq!(error("√(-4)"), ErrorCalculadora::RaizDeNegativo);
    assert_eq!(error("√(2−5)"), ErrorCalculadora::RaizDeNegativo);
}

#[test]
fn expresiones_incorrectas() {
    assert_eq!(error(""), ErrorCalculadora::ExpresionVacia);
    assert_eq!(error("2+"), ErrorCalculadora::ExpresionIncompleta);
    assert_eq!(error("(2+3"), ErrorCalculadora::ParentesisSinCerrar);
    assert_eq!(error("2+3)"), ErrorCalculadora::ParentesisDeMas);
    assert_eq!(error("2××3"), ErrorCalculadora::OperadorMalColocado);
    assert!(evaluar_expresion("()").is_err());
    assert!(evaluar_expresion("÷5").is_err());
    assert!(evaluar_expresion("2+×3").is_err());
    assert!(evaluar_expresion("5@2").is_err());
}

#[test]
fn formato_en_espanol() {
    assert_eq!(formatear_resultado(0.0), "0");
    assert_eq!(formatear_resultado(-0.0), "0");
    assert_eq!(formatear_resultado(42.0), "42");
    assert_eq!(formatear_resultado(-7.0), "-7");
    assert_eq!(formatear_resultado(0.5), "0,5");
    assert_eq!(formatear_resultado(2.25), "2,25");
    assert_eq!(formatear_resultado(0.30000000000000004), "0,3");
    assert_eq!(formatear_resultado(123_456_789_120.4), "123456789120");
    // Notación científica solo en extremos.
    let grande = formatear_resultado(1.23456789e20);
    assert!(grande.contains('e'), "obtenido: {grande}");
    assert!(grande.contains(','), "obtenido: {grande}");
    let pequeno = formatear_resultado(1.5e-9);
    assert!(pequeno.contains('e'), "obtenido: {pequeno}");
}

#[test]
fn texto_plano_sirve_para_seguir_calculando() {
    assert_eq!(texto_plano(5.0), "5");
    assert_eq!(texto_plano(0.5), "0,5");
    assert_eq!(valor(&format!("{}+1", texto_plano(0.5))), 1.5);
}

#[test]
fn notacion_cientifica_se_puede_reutilizar() {
    assert_eq!(valor("1,5e-8"), 1.5e-8);
    assert_eq!(valor("1,5E+3+2"), 1502.0);
    assert_eq!(valor("2×e-3"), 2.0 * std::f64::consts::E - 3.0);
    let pequeno = 0.000000123456789012;
    assert!((valor(&formatear_resultado(pequeno)) - pequeno).abs() < 1e-18);
}

#[test]
fn no_se_interpretan_separadores_invalidos_como_multiplicacion() {
    for texto in ["1,2,3", "1.2.3", "5..2", "1 2"] {
        assert!(evaluar_expresion(texto).is_err(), "{texto}");
    }
}

#[test]
fn entradas_muy_largas_no_desbordan_la_pila() {
    let texto = "-".repeat(300) + "1";
    assert_eq!(error(&texto), ErrorCalculadora::ExpresionDemasiadoLarga);
    let texto = format!("{}1{}", "(".repeat(300), ")".repeat(300));
    assert_eq!(error(&texto), ErrorCalculadora::ExpresionDemasiadoLarga);
    assert_eq!(
        error(&"9".repeat(5000)),
        ErrorCalculadora::ExpresionDemasiadoLarga
    );
}
