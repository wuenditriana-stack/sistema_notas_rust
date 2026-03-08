pub struct Notas {
    nota1: f32,
    nota2: f32,
}

impl Notas {

    pub fn new(n1: f32, n2: f32) -> Self {
        Self {
            nota1: n1,
            nota2: n2,
        }
    }

    pub fn promedio(&self) -> f32 {
        (self.nota1 + self.nota2) / 2.0
    }

    pub fn estado(&self) -> String {

        let p = self.promedio();

        if p < 2.0 {
            "Pierde".to_string()
        } else if p < 3.0 {
            "Habilita".to_string()
        } else {
            "Gana".to_string()
        }

    }

}