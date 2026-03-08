use crate::persona::Persona;
use crate::notas::Notas;

pub struct Estudiante {

    persona: Persona,
    asignatura: String,
    notas: Notas,

}

impl Estudiante {

    pub fn new(
        nombre: String,
        documento: String,
        asignatura: String,
        n1: f32,
        n2: f32
    ) -> Self {

        Self {

            persona: Persona::new(nombre, documento),
            asignatura,
            notas: Notas::new(n1, n2),

        }

    }

    pub fn nombre(&self) -> &String {
        self.persona.get_nombre()
    }

    pub fn documento(&self) -> &String {
        self.persona.get_documento()
    }

    pub fn asignatura(&self) -> &String {
        &self.asignatura
    }

    pub fn promedio(&self) -> f32 {
        self.notas.promedio()
    }

    pub fn estado(&self) -> String {
        self.notas.estado()
    }

}