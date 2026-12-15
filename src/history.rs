//! Historial de cálculos completados.
//!
//! Guarda cada expresión evaluada con éxito junto con su resultado,
//! tanto numérico como ya formateado en español para mostrarlo en el
//! panel lateral.

use crate::calc::formatear_resultado;

/// Una entrada del historial: la expresión tal como se escribió,
/// el valor numérico y su texto formateado en español.
#[derive(Debug, Clone, PartialEq)]
pub struct EntradaHistorial {
    pub expresion: String,
    pub resultado: f64,
    pub texto_resultado: String,
}

/// Colección de entradas del historial, en orden de creación.
#[derive(Debug, Clone, Default)]
pub struct Historial {
    entradas: Vec<EntradaHistorial>,
}

impl Historial {
    /// Añade un cálculo completado al final del historial.
    pub fn agregar(&mut self, expresion: &str, resultado: f64) {
        self.entradas.push(EntradaHistorial {
            expresion: expresion.to_owned(),
            resultado,
            texto_resultado: formatear_resultado(resultado),
        });
    }

    /// Borra todas las entradas.
    pub fn borrar_todo(&mut self) {
        self.entradas.clear();
    }

    /// Todas las entradas, de la más antigua a la más reciente.
    pub fn entradas(&self) -> &[EntradaHistorial] {
        &self.entradas
    }

    pub fn esta_vacio(&self) -> bool {
        self.entradas.is_empty()
    }
}

#[cfg(test)]
mod pruebas {
    use super::Historial;

    #[test]
    fn agregar_y_borrar() {
        let mut historial = Historial::default();
        assert!(historial.esta_vacio());

        historial.agregar("2+3", 5.0);
        historial.agregar("50%", 0.5);

        assert_eq!(historial.entradas().len(), 2);
        assert_eq!(historial.entradas()[0].expresion, "2+3");
        assert_eq!(historial.entradas()[0].resultado, 5.0);
        assert_eq!(historial.entradas()[1].texto_resultado, "0,5");

        historial.borrar_todo();
        assert!(historial.esta_vacio());
        assert_eq!(historial.entradas().len(), 0);
    }
}
