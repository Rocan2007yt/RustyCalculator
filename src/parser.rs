//! Análisis de expresiones de la calculadora.
//!
//! Este módulo convierte el texto escrito por el usuario en un árbol de
//! sintaxis (AST) aplicando un analizador descendente recursivo con la
//! precedencia habitual:
//!
//! 1. Paréntesis, funciones y constantes.
//! 2. Postfijos `%` (porcentaje) y `²` (cuadrado).
//! 3. Potencia `^`, asociativa por la derecha (`2^3^2 = 2^(3^2)`).
//! 4. Signo unario (`-` delante de un número).
//! 5. Multiplicación y división (también implícita: `2π`, `3(4)`).
//! 6. Suma y resta.
//!
//! No calcula nada todavía: eso lo hace [`crate::calc`].

use std::fmt;

pub(crate) const MAX_EXPRESION_BYTES: usize = 4096;

/// Errores posibles al analizar o evaluar una expresión.
/// Todos los mensajes están en español para mostrarlos en pantalla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCalculadora {
    DivisionPorCero,
    RaizDeNegativo,
    ParentesisSinCerrar,
    ParentesisDeMas,
    ExpresionVacia,
    ExpresionIncompleta,
    OperadorMalColocado,
    FaltaCierreValorAbsoluto,
    CaracterInvalido(char),
    PotenciaInvalida,
    ResultadoNoValido,
    ExpresionDemasiadoLarga,
}

impl fmt::Display for ErrorCalculadora {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mensaje = match self {
            Self::DivisionPorCero => "No se puede dividir entre cero".to_owned(),
            Self::RaizDeNegativo => {
                "La raíz cuadrada de un número negativo no es válida".to_owned()
            }
            Self::ParentesisSinCerrar => "Falta un paréntesis de cierre".to_owned(),
            Self::ParentesisDeMas => "Hay un paréntesis de cierre de más".to_owned(),
            Self::ExpresionVacia => "Escribe una operación primero".to_owned(),
            Self::ExpresionIncompleta => "La expresión está incompleta".to_owned(),
            Self::OperadorMalColocado => "Hay un operador en un lugar no válido".to_owned(),
            Self::FaltaCierreValorAbsoluto => {
                "Falta el símbolo de cierre del valor absoluto (|)".to_owned()
            }
            Self::CaracterInvalido(c) => format!("El carácter «{c}» no es válido"),
            Self::PotenciaInvalida => "Esa potencia no tiene un resultado real".to_owned(),
            Self::ResultadoNoValido => "El resultado no es válido o es demasiado grande".to_owned(),
            Self::ExpresionDemasiadoLarga => "La expresión es demasiado larga".to_owned(),
        };
        f.write_str(&mensaje)
    }
}

impl std::error::Error for ErrorCalculadora {}

/// Árbol de sintaxis de una expresión analizada.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Numero(f64),
    Suma(Box<Expr>, Box<Expr>),
    Resta(Box<Expr>, Box<Expr>),
    Multiplicacion(Box<Expr>, Box<Expr>),
    Division(Box<Expr>, Box<Expr>),
    Potencia(Box<Expr>, Box<Expr>),
    Negativo(Box<Expr>),
    Porcentaje(Box<Expr>),
    Cuadrado(Box<Expr>),
    RaizCuadrada(Box<Expr>),
    ValorAbsoluto(Box<Expr>),
}

/// Símbolos internos del analizador léxico.
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Numero(f64),
    Mas,
    Menos,
    Por,
    Division,
    Potencia,
    Porcentaje,
    Cuadrado,
    AbreParentesis,
    CierraParentesis,
    Raiz,
    Absoluto,
    Pi,
    ConstanteE,
}

/// Convierte el texto de la pantalla en una lista de símbolos.
/// Acepta tanto los símbolos de la pantalla (`×`, `÷`, `−`, `,`)
/// como sus equivalentes de teclado (`*`, `/`, `-`, `.`).
fn tokenizar(texto: &str) -> Result<Vec<Token>, ErrorCalculadora> {
    // Limitar tanto el texto como los nodos recursivos del analizador.
    if texto.len() > MAX_EXPRESION_BYTES {
        return Err(ErrorCalculadora::ExpresionDemasiadoLarga);
    }
    let mut tokens = Vec::new();
    let mut caracteres = texto.chars().peekable();

    while let Some(c) = caracteres.next() {
        if tokens.len() >= 256 && !c.is_whitespace() {
            return Err(ErrorCalculadora::ExpresionDemasiadoLarga);
        }
        match c {
            ' ' | '\t' | '\n' | '\r' => {}
            '0'..='9' | ',' | '.' => {
                if matches!(tokens.last(), Some(Token::Numero(_))) {
                    return Err(ErrorCalculadora::OperadorMalColocado);
                }
                let mut texto_numero = String::new();
                let mut separador_usado = c == ',' || c == '.';
                if separador_usado {
                    if !caracteres.peek().is_some_and(|s| s.is_ascii_digit()) {
                        return Err(ErrorCalculadora::CaracterInvalido(c));
                    }
                    texto_numero.push_str("0.");
                } else {
                    texto_numero.push(c);
                }
                while let Some(&siguiente) = caracteres.peek() {
                    if siguiente.is_ascii_digit() {
                        texto_numero.push(siguiente);
                        caracteres.next();
                    } else if siguiente == ',' || siguiente == '.' {
                        if separador_usado {
                            return Err(ErrorCalculadora::CaracterInvalido(siguiente));
                        }
                        separador_usado = true;
                        texto_numero.push('.');
                        caracteres.next();
                    } else {
                        break;
                    }
                }
                // Aceptar los resultados copiados en notación científica.
                // La constante de Euler sigue disponible sola o con ×e.
                if matches!(caracteres.peek(), Some('e' | 'E')) {
                    let mut exponente = caracteres.clone();
                    exponente.next();
                    if matches!(exponente.peek(), Some('+' | '-' | '−')) {
                        exponente.next();
                    }
                    if exponente.peek().is_some_and(|s| s.is_ascii_digit()) {
                        caracteres.next();
                        texto_numero.push('e');
                        if matches!(caracteres.peek(), Some('+' | '-' | '−')) {
                            let signo = caracteres.next().unwrap();
                            texto_numero.push(if signo == '−' { '-' } else { signo });
                        }
                        while let Some(&digito) = caracteres.peek() {
                            if !digito.is_ascii_digit() {
                                break;
                            }
                            texto_numero.push(digito);
                            caracteres.next();
                        }
                    }
                }
                let valor: f64 = texto_numero
                    .parse()
                    .map_err(|_| ErrorCalculadora::CaracterInvalido(c))?;
                if !valor.is_finite() {
                    return Err(ErrorCalculadora::ResultadoNoValido);
                }
                tokens.push(Token::Numero(valor));
            }
            '+' => tokens.push(Token::Mas),
            '-' | '−' | '–' => tokens.push(Token::Menos),
            '*' | '×' => tokens.push(Token::Por),
            '/' | '÷' => tokens.push(Token::Division),
            '^' | '˄' => tokens.push(Token::Potencia),
            '%' => tokens.push(Token::Porcentaje),
            '²' => tokens.push(Token::Cuadrado),
            '(' => tokens.push(Token::AbreParentesis),
            ')' => tokens.push(Token::CierraParentesis),
            '√' => tokens.push(Token::Raiz),
            '|' => tokens.push(Token::Absoluto),
            'π' => tokens.push(Token::Pi),
            'e' | 'E' => tokens.push(Token::ConstanteE),
            otro => return Err(ErrorCalculadora::CaracterInvalido(otro)),
        }
    }
    Ok(tokens)
}

/// Analizador descendente recursivo sobre la lista de símbolos.
struct Analizador {
    tokens: Vec<Token>,
    posicion: usize,
    /// Cuántos valores absolutos hay abiertos. Mientras haya alguno,
    /// una `|` cierra el más interno en vez de abrir un factor nuevo
    /// (si no, `|-7|` se leería como `|(-7|…` sin terminar).
    absolutos_abiertos: usize,
}

impl Analizador {
    fn actual(&self) -> Option<&Token> {
        self.tokens.get(self.posicion)
    }

    fn avanzar(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.posicion).cloned();
        if token.is_some() {
            self.posicion += 1;
        }
        token
    }

    /// Suma y resta (la precedencia más baja).
    fn expresion(&mut self) -> Result<Expr, ErrorCalculadora> {
        let mut izquierda = self.termino()?;
        loop {
            match self.actual() {
                Some(Token::Mas) => {
                    self.avanzar();
                    let derecha = self.termino()?;
                    izquierda = Expr::Suma(Box::new(izquierda), Box::new(derecha));
                }
                Some(Token::Menos) => {
                    self.avanzar();
                    let derecha = self.termino()?;
                    izquierda = Expr::Resta(Box::new(izquierda), Box::new(derecha));
                }
                _ => break,
            }
        }
        Ok(izquierda)
    }

    /// Multiplicación y división, incluida la multiplicación implícita
    /// como en `2π`, `3(4)` o `(2)(3)`.
    fn termino(&mut self) -> Result<Expr, ErrorCalculadora> {
        let mut izquierda = self.unario()?;
        loop {
            match self.actual() {
                Some(Token::Por) => {
                    self.avanzar();
                    let derecha = self.unario()?;
                    izquierda = Expr::Multiplicacion(Box::new(izquierda), Box::new(derecha));
                }
                Some(Token::Division) => {
                    self.avanzar();
                    let derecha = self.unario()?;
                    izquierda = Expr::Division(Box::new(izquierda), Box::new(derecha));
                }
                Some(
                    Token::Numero(_)
                    | Token::AbreParentesis
                    | Token::Raiz
                    | Token::Pi
                    | Token::ConstanteE,
                ) => {
                    // Multiplicación implícita entre dos factores seguidos.
                    let derecha = self.unario()?;
                    izquierda = Expr::Multiplicacion(Box::new(izquierda), Box::new(derecha));
                }
                Some(Token::Absoluto) if self.absolutos_abiertos == 0 => {
                    // Multiplicación implícita por un valor absoluto,
                    // solo cuando no hay ninguno abierto esperando cierre.
                    let derecha = self.unario()?;
                    izquierda = Expr::Multiplicacion(Box::new(izquierda), Box::new(derecha));
                }
                _ => break,
            }
        }
        Ok(izquierda)
    }

    /// Signo unario: se aplica después de leer un `-` delante de un número.
    fn unario(&mut self) -> Result<Expr, ErrorCalculadora> {
        match self.actual() {
            Some(Token::Menos) => {
                self.avanzar();
                Ok(Expr::Negativo(Box::new(self.unario()?)))
            }
            Some(Token::Mas) => {
                self.avanzar();
                self.unario()
            }
            _ => self.potencia(),
        }
    }

    /// Potencia `^`, asociativa por la derecha: `2^3^2` es `2^(3^2) = 512`.
    fn potencia(&mut self) -> Result<Expr, ErrorCalculadora> {
        let base = self.postfijo()?;
        if matches!(self.actual(), Some(Token::Potencia)) {
            self.avanzar();
            // El exponente se analiza como `unario`, que a su vez puede
            // contener otra potencia: así queda asociativa por la derecha
            // y admite exponentes negativos como `2^-2`.
            let exponente = self.unario()?;
            Ok(Expr::Potencia(Box::new(base), Box::new(exponente)))
        } else {
            Ok(base)
        }
    }

    /// Operadores postfijos: `%` (porcentaje) y `²` (cuadrado).
    fn postfijo(&mut self) -> Result<Expr, ErrorCalculadora> {
        let mut valor = self.primario()?;
        loop {
            match self.actual() {
                Some(Token::Porcentaje) => {
                    self.avanzar();
                    valor = Expr::Porcentaje(Box::new(valor));
                }
                Some(Token::Cuadrado) => {
                    self.avanzar();
                    valor = Expr::Cuadrado(Box::new(valor));
                }
                _ => break,
            }
        }
        Ok(valor)
    }

    fn primario(&mut self) -> Result<Expr, ErrorCalculadora> {
        match self.avanzar() {
            Some(Token::Numero(valor)) => Ok(Expr::Numero(valor)),
            Some(Token::Pi) => Ok(Expr::Numero(std::f64::consts::PI)),
            Some(Token::ConstanteE) => Ok(Expr::Numero(std::f64::consts::E)),
            Some(Token::AbreParentesis) => {
                let interior = self.expresion()?;
                match self.avanzar() {
                    Some(Token::CierraParentesis) => Ok(interior),
                    _ => Err(ErrorCalculadora::ParentesisSinCerrar),
                }
            }
            Some(Token::Raiz) => {
                let valor = self.unario()?;
                Ok(Expr::RaizCuadrada(Box::new(valor)))
            }
            Some(Token::Absoluto) => {
                self.absolutos_abiertos += 1;
                let interior = self.expresion()?;
                self.absolutos_abiertos -= 1;
                match self.avanzar() {
                    Some(Token::Absoluto) => Ok(Expr::ValorAbsoluto(Box::new(interior))),
                    _ => Err(ErrorCalculadora::FaltaCierreValorAbsoluto),
                }
            }
            Some(Token::CierraParentesis) => Err(ErrorCalculadora::OperadorMalColocado),
            Some(_) => Err(ErrorCalculadora::OperadorMalColocado),
            None => Err(ErrorCalculadora::ExpresionIncompleta),
        }
    }
}

/// Analiza el texto de la pantalla y devuelve su árbol de sintaxis.
pub fn analizar(texto: &str) -> Result<Expr, ErrorCalculadora> {
    if texto.trim().is_empty() {
        return Err(ErrorCalculadora::ExpresionVacia);
    }
    let tokens = tokenizar(texto)?;
    if tokens.is_empty() {
        return Err(ErrorCalculadora::ExpresionVacia);
    }
    let mut analizador = Analizador {
        tokens,
        posicion: 0,
        absolutos_abiertos: 0,
    };
    let expr = analizador.expresion()?;
    match analizador.actual() {
        None => Ok(expr),
        Some(Token::CierraParentesis) => Err(ErrorCalculadora::ParentesisDeMas),
        Some(_) => Err(ErrorCalculadora::OperadorMalColocado),
    }
}
