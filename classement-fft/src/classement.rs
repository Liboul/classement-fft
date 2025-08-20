use crate::types::*;
use std::collections::HashMap;

/// Structure pour stocker les détails d'un bilan
#[derive(Debug, Clone)]
pub struct BilanDetails {
    pub total_points: u32,
    pub retenues: Vec<(String, u32)>,
    pub seuil: u32,
    pub score_v: u32,
    pub score_e: u32,
    pub score_i: u32,
    pub score_g: u32,
    pub score_total_veig: u32,
    pub v_victoires: u32,
    pub e_defaites_egal: u32,
    pub i_defaites_inf: u32,
    pub g_defaites_2inf: u32,
    pub nb_victoires_base: u32,
    pub bonus_victoires: u32,
    pub nb_victoires_total: u32,
}

/// Calcule le bonus de victoires selon le barème officiel FFT
fn calculer_bonus_victoires(echelon: &str, score_veig: u32) -> u32 {
    let barème = if TROISIEME_SERIE.contains(&echelon) {
        BONUS_3EME_SERIE
    } else if DEUXIEME_SERIE_POSITIVE.contains(&echelon) {
        BONUS_2EME_SERIE_POSITIVE
    } else {
        return 0;
    };

    for (seuil, bonus) in barème {
        if score_veig <= *seuil {
            return *bonus;
        }
    }
    0
}

/// Calcule le bilan à un échelon donné
pub fn bilan_a_classement(
    echelon_calcule: &str,
    resultats: &[PalmaresEntry],
    rank_index: &HashMap<String, usize>,
) -> (u32, bool, BilanDetails) {
    let rc = rank_index.get(echelon_calcule).unwrap_or(&0);
    
    // Trouver le seuil et nmax pour cet échelon
    let (seuil, nmax) = MEN_THRESHOLDS
        .iter()
        .find(|(echelon, _)| *echelon == echelon_calcule)
        .map(|(_, values)| *values)
        .unwrap_or((0, 0));

    // Comptage V-E-2I-5G (vraies règles FFT)
    let mut v_victoires = 0;      // V : Nombre de Victoires dans le palmarès (WO compris)
    let mut e_defaites_egal = 0;  // E : Nombre de défaites à échelon Égal (Hors WO)
    let mut i_defaites_inf = 0;   // I : Nombre de défaites à échelon directement Inférieur (Hors WO)
    let mut g_defaites_2inf = 0;  // G : Nombre de défaites à 2 échelons inférieurs ou plus

    // Liste des victoires avec leurs points
    let mut victoires = Vec::new();
    
    for entry in resultats {
        let diff = rank_index.get(&entry.adv).unwrap_or(&0).wrapping_sub(*rc) as i32;
        
        if entry.issue == "V" {
            // Victoire : on compte pour V et on ajoute aux points
            v_victoires += 1;
            let pts = points_victoire_par_diff(diff);
            victoires.push((entry.adv.clone(), pts, diff));
        } else if entry.issue == "D" {
            // Défaite : on compte pour E, I ou G selon l'écart
            match diff {
                0 => e_defaites_egal += 1,
                -1 => i_defaites_inf += 1,
                diff if diff <= -2 => g_defaites_2inf += 1,
                _ => {}
            }
        }
    }

    // Calcul du score V-E-2I-5G
    let score_v = v_victoires;
    let score_e = e_defaites_egal;
    let score_i = i_defaites_inf * 2;  // multiplié par 2
    let score_g = g_defaites_2inf * 5; // multiplié par 5
    
    let score_total_veig = score_v + score_e + score_i + score_g;
    
    // Calcul du nombre total de victoires prises en compte
    let bonus_victoires = calculer_bonus_victoires(echelon_calcule, score_total_veig);
    let nb_victoires_base = nmax;  // nmax = nombre de victoires de base
    let nb_victoires_total = nb_victoires_base + bonus_victoires;
    
    // On trie les victoires par points décroissants
    victoires.sort_by(|a, b| b.1.cmp(&a.1));
    
    // On prend les meilleures victoires jusqu'au nombre total calculé
    let nb_victoires_retenues = nb_victoires_total.min(victoires.len() as u32);
    let retenues: Vec<(String, u32)> = victoires
        .iter()
        .take(nb_victoires_retenues as usize)
        .map(|(adv, pts, _)| (adv.clone(), *pts))
        .collect();
    
    let total: u32 = retenues.iter().map(|(_, pts)| pts).sum();

    // Vérification finale : points suffisants
    let ok = total >= seuil;

    let details = BilanDetails {
        total_points: total,
        retenues,
        seuil,
        score_v,
        score_e,
        score_i,
        score_g,
        score_total_veig,
        v_victoires,
        e_defaites_egal,
        i_defaites_inf,
        g_defaites_2inf,
        nb_victoires_base,
        bonus_victoires,
        nb_victoires_total,
    };

    (total, ok, details)
}

/// Calcule le bilan final en montant cran par cran
pub fn bilan_final(
    classement_depart: &str,
    resultats: &[PalmaresEntry],
) -> (String, Vec<(String, u32, bool, BilanDetails)>) {
    let rank_index = get_rank_index();
    let mut echelon_final = classement_depart.to_string();
    let start_index = rank_index.get(classement_depart).unwrap_or(&0);
    let mut bilans_intermediaires = Vec::new();
    
    for i in *start_index..ECHELONS_ORDER.len() {
        let echelon = ECHELONS_ORDER[i];
        
        // Vérifier si l'échelon a des seuils définis
        if !MEN_THRESHOLDS.iter().any(|(e, _)| *e == echelon) {
            continue;
        }
            
        let (total, ok, details) = bilan_a_classement(echelon, resultats, &rank_index);
        bilans_intermediaires.push((echelon.to_string(), total, ok, details.clone()));
        
        // Si le joueur a assez de points ET respecte toutes les conditions
        if ok {
            echelon_final = echelon.to_string();
        }
        // Si le joueur n'a PAS assez de points, on s'arrête là
        else if total < details.seuil {
            break;
        }
        // Si le joueur a assez de points mais ne respecte pas toutes les conditions,
        // on continue à tester les classements supérieurs car il pourrait y arriver
    }
    
    (echelon_final, bilans_intermediaires)
}

/// Affiche le résumé et tous les bilans intermédiaires
pub fn afficher_bilans(
    classement_depart: &str,
    classement_final: &str,
    resultats: &[PalmaresEntry],
    bilans_intermediaires: &[(String, u32, bool, BilanDetails)],
) {
    println!("Classement de départ: {}", classement_depart);
    println!("Nombre de résultats: {}", resultats.len());
    println!("Classement final calculé: {}", classement_final);
    
    // Affichage de tous les bilans intermédiaires
    println!("\n--- Bilans intermédiaires ---");
    for (echelon, total, ok, details) in bilans_intermediaires {
        println!("\n📊 Classement {}:", echelon);
        println!("  Total points: {}", total);
        println!("  Seuil requis: {}", details.seuil);
        println!("  Score V-E-2I-5G: {}", details.score_total_veig);
        println!("  Victoires: base {} + bonus {} = {}", 
                 details.nb_victoires_base, details.bonus_victoires, details.nb_victoires_total);
        println!("  Montée possible: {}", if *ok { "✅ OUI" } else { "❌ NON" });
        
        println!("  Points retenus (top {}):", details.retenues.len());
        for (adversaire, points) in &details.retenues {
            println!("    V {}: {} points", adversaire, points);
        }
    }
}
