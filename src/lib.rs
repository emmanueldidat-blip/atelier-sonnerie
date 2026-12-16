#![cfg(target_os = "android")]

mod stockage;

use rand::Rng;
use slint::ComponentHandle;
use std::{cell::RefCell, f32::consts::TAU, rc::Rc};

const HZ: u32 = 22_050;

slint::slint! {
    import { Button, VerticalBox } from "std-widgets.slint";

    export component Atelier inherits Window {
        title: "Atelier sonnerie";
        in-out property <string> statut: "Choisissez un type de son.";
        in-out property <bool> melodie-prete: false;

        callback composer(bool);
        callback enregistrer();

        VerticalBox {
            padding: 16px;
            spacing: 12px;

            Button {
                text: "Créer une sonnerie";
                clicked => { root.composer(false); }
            }

            Button {
                text: "Créer une alerte de message";
                clicked => { root.composer(true); }
            }

            Button {
                text: "Enregistrer en WAV";
                enabled: root.melodie-prete;
                clicked => { root.enregistrer(); }
            }

            Text {
                text: root.statut;
                wrap: word-wrap;
            }
        }
    }
}

fn composer(court: bool) -> Vec<i16> {
    let gamme = [0, 2, 4, 7, 9, 12];
    let mut hasard = rand::thread_rng();
    let nombre_notes = if court { 3 } else { 16 };
    let taille_note = if court { HZ / 6 } else { HZ / 3 } as usize;
    let mut pcm = Vec::with_capacity(nombre_notes * taille_note);

    for _ in 0..nombre_notes {
        let note = gamme[hasard.gen_range(0..gamme.len())];
        let frequence = 440.0 * 2.0_f32.powf(note as f32 / 12.0);

        for n in 0..taille_note {
            let temps = n as f32 / HZ as f32;
            let restant = (taille_note - 1 - n) as f32 / HZ as f32;
            let attaque = (temps / 0.01).min(1.0);
            let fin = (restant / 0.04).min(1.0);
            let onde = (TAU * frequence * temps).sin();

            pcm.push((12_000.0 * onde * attaque * fin) as i16);
        }
    }

    pcm
}

#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let dossier = app.internal_data_path();
    slint::android::init(app).expect("Initialisation Android impossible");

    let ui = Atelier::new().expect("Création de l’écran impossible");
    let melodie = Rc::new(RefCell::new(Vec::<i16>::new()));

    let melodie_a_remplir = Rc::clone(&melodie);
    let ecran = ui.as_weak();

    ui.on_composer(move |court| {
        let pcm = composer(court);
        let duree = pcm.len() as f32 / HZ as f32;
        *melodie_a_remplir.borrow_mut() = pcm;

        if let Some(ui) = ecran.upgrade() {
            ui.set_melodie_prete(true);
            ui.set_statut(format!("Mélodie générée : {duree:.1} s").into());
        }
    });

    let ecran = ui.as_weak();

    ui.on_enregistrer(move || {
        let pcm = melodie.borrow();

        let message = if pcm.is_empty() {
            "Créez d’abord une mélodie.".to_string()
        } else if let Some(dossier) = &dossier {
            let chemin = dossier.join("melodie.wav");

            match stockage::enregistrer_wav(&chemin, pcm.as_slice(), HZ) {
                Ok(()) => "melodie.wav enregistré dans l’application.".to_string(),
                Err(erreur) => format!("Enregistrement impossible : {erreur}"),
            }
        } else {
            "Dossier de l’application introuvable.".to_string()
        };

        if let Some(ui) = ecran.upgrade() {
            ui.set_statut(message.into());
        }
    });

    ui.run().expect("Lancement de l’application impossible");
}
