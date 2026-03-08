mod persona;
mod notas;
mod estudiante;

use estudiante::Estudiante;
use eframe::egui;

struct App {

    nombre: String,
    documento: String,
    asignatura: String,
    nota1: String,
    nota2: String,

    estudiantes: Vec<Estudiante>,

}

impl Default for App {

    fn default() -> Self {

        Self {

            nombre: String::new(),
            documento: String::new(),
            asignatura: String::new(),
            nota1: String::new(),
            nota2: String::new(),

            estudiantes: Vec::new(),

        }

    }

}

impl eframe::App for App {

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        egui::CentralPanel::default().show(ctx, |ui| {

            ui.heading("Sistema de Gestión de Notas");

            ui.separator();

            ui.label("Nombre del estudiante");
            ui.text_edit_singleline(&mut self.nombre);

            ui.label("Documento");
            ui.text_edit_singleline(&mut self.documento);

            ui.label("Asignatura");
            ui.text_edit_singleline(&mut self.asignatura);

            ui.label("Nota 1");
            ui.text_edit_singleline(&mut self.nota1);

            ui.label("Nota 2");
            ui.text_edit_singleline(&mut self.nota2);

            ui.separator();

            if ui.button("Guardar estudiante").clicked() {

                let n1: f32 = self.nota1.parse().unwrap_or(0.0);
                let n2: f32 = self.nota2.parse().unwrap_or(0.0);

                let estudiante = Estudiante::new(
                    self.nombre.clone(),
                    self.documento.clone(),
                    self.asignatura.clone(),
                    n1,
                    n2,
                );

                self.estudiantes.push(estudiante);

                self.nombre.clear();
                self.documento.clear();
                self.asignatura.clear();
                self.nota1.clear();
                self.nota2.clear();

            }

            ui.separator();

            ui.heading("Lista de estudiantes");

            egui::Grid::new("tabla")
                .striped(true)
                .show(ui, |ui| {

                    ui.label("Nombre");
                    ui.label("Documento");
                    ui.label("Asignatura");
                    ui.label("Promedio");
                    ui.label("Estado");
                    ui.label("Acción");
                    ui.end_row();

                    let mut eliminar: Option<usize> = None;

                    for (i, e) in self.estudiantes.iter().enumerate() {

                        ui.label(e.nombre());
                        ui.label(e.documento());
                        ui.label(e.asignatura());
                        ui.label(format!("{:.2}", e.promedio()));
                        ui.label(e.estado());

                        if ui.button("Eliminar").clicked() {
                            eliminar = Some(i);
                        }
                        
                        ui.end_row();

                    }

                    if let Some(i) = eliminar {
                        self.estudiantes.remove(i);
                    }

                });

        });

    }

}

fn main() {

    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Sistema de Notas",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    ).unwrap();

}