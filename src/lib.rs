#![cfg(target_os = "androïde")]

utiliser rand::Rng;
utiliser slint::ComposantHandle;
utiliser std::f32::consts::TAU;

const HZ: usize = 22_050;

slint::slint! {
    importer { Bouton, VerticalBox } de "std-widgets.slint";

    composant d'exportation Atelier hérite de Window {
        titre: "Atelier sonnerie";
        statut de propriété in-out <string> : "Choisissez un type de son.";
        compositeur de rappel(bool);

        Boîte verticale {
            rembourrage: 16px;
            espacement: 12px;

            Bouton {
                texte: "Créer une sonnerie";
                cliqué => { root.composer(faux); }
            }

            Bouton {
                texte: "Créer une alerte de message";
                cliqué => { root.composer(vrai); }
            }

            Texte {
                texte : root.statut ;
                enveloppeur : enveloppement de mots ;
            }
        }
    }
}

fn compositeur(tribunal: bool) -> Vec<i16> {
    laisser-gamme = [0, 2, 4, 7, 9, 12];
    laisser mut hasard = rand::thread_rng();
    laisser nombre_notes = si tribunal { 3 } autre { 16 };
    laisser echantillons_par_note = si tribunal { HZ / 6 } else { HZ / 3 };
    laisser mut pcm = Vec::avec_capacité(nombre_notes * echantillons_par_note);

    verset _ dans 0..nombre_notes {
        note de laisser = gammé[hasard.gen_range(0..gamme.len())];
        laisser séquence = 440,0 * 2.0_f32.powf(note as f32 / 12.0);

        verser et dans 0..echantillons_par_note {
            laisser t = n comme f32 / HZ comme f32;
            laisser reposer = (echantillons_par_note - 1 - n) as f32 / HZ as f32;
            laisser attaquer = (t / 0,01).min(1.0);
            laisser ailette = (restant / 0,04).min(1.0);
            laisser onde = (TAU * fréquence * t).péché();
            pcm.pousseur((12_000,0 * onde * attaque * ailette) as i16);
        }
    }

    pcm
}

#[dangereux(non_mangle)]
fn android_main(application: slint::android::AndroidApp) {
    slint::android::init(application).assistant(« Initialisation d'Android impossible »);

    laisser ui = Atelier::nouveau().assistant("Création de l'écran impossible");
    laisser ui_faible = ui.as_faible();
    laisser mut mélodie = Vec::nouveau();

    oui.sur_compositeur(réprobateur |tribunal| {
        mélodie.clair();
        mélodie.étendre(compositeur(tribunal));

        si laisser Quelques(ui) = ui_faible.mise à nouveau() {
            laisser dure = mélodie.len() comme f32 / HZ as f32;
            oui.set_statut(format!("Mélodie génétique : {duree:.1} s").into());
        }
    });

    oui.courir().assistant(« Lancement de l'application impossible »);
}
