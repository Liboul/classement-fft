use classement_fft::{PalmaresEntry, bilan_final, afficher_bilans};

fn main() {
    // Test du scénario: joueur classé 15/1 avec ses résultats
    let classement_depart = "15/1";
    
    // Création de la liste des résultats fournis par l'utilisateur
    let resultats_exemple = vec![
        PalmaresEntry::new("V", "15/2"),
        PalmaresEntry::new("V", "15/2"),
        PalmaresEntry::new("V", "15"),
        PalmaresEntry::new("V", "15"),
        PalmaresEntry::new("V", "5/6"),
        PalmaresEntry::new("V", "5/6"),
        PalmaresEntry::new("V", "5/6"),
        PalmaresEntry::new("V", "4/6"),
        PalmaresEntry::new("V", "4/6"),
        PalmaresEntry::new("V", "3/6"),
        PalmaresEntry::new("D", "2/6"),
        PalmaresEntry::new("D", "3/6"),
    ];
    
    // Appel de la fonction bilan_final
    let (classement_final, bilans_intermediaires) = bilan_final(
        classement_depart, 
        &resultats_exemple
    );
    
    // Affichage des bilans avec la fonction dédiée
    afficher_bilans(
        classement_depart, 
        &classement_final, 
        &resultats_exemple, 
        &bilans_intermediaires
    );
}
