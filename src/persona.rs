pub struct Persona {
    nombre: String,
    documento: String,
}

impl Persona {

    pub fn new(nombre: String, documento: String) -> Self {
        Self { nombre, documento }
    }

    pub fn get_nombre(&self) -> &String {
        &self.nombre
    }

    pub fn get_documento(&self) -> &String {
        &self.documento
    }

}
