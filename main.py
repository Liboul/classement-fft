#!/usr/bin/env python3
"""
Main script for Classement FFT calculation
"""

from lib import PalmaresEntry, bilan_final, afficher_bilans


def main():
    """Main function with example usage"""
    # Test du scénario: joueur classé 15/1 avec ses résultats
    classement_depart = "15/1"

    # Création de la liste des résultats fournis par l'utilisateur
    # Même données que la version Rust
    resultats_exemple = [
        PalmaresEntry("V", "15/2"),
        PalmaresEntry("V", "15/2"),
        PalmaresEntry("V", "15"),
        PalmaresEntry("V", "15"),
        PalmaresEntry("V", "5/6"),
        PalmaresEntry("V", "5/6"),
        PalmaresEntry("V", "5/6"),
        PalmaresEntry("V", "4/6"),
        PalmaresEntry("V", "4/6"),
        PalmaresEntry("V", "3/6"),
        PalmaresEntry("D", "2/6"),
        PalmaresEntry("D", "3/6"),
    ]

    # Appel de la fonction bilan_final
    classement_final, bilans_intermediaires = bilan_final(
        classement_depart, resultats_exemple
    )

    # Affichage des bilans avec la fonction dédiée
    afficher_bilans(
        classement_depart, classement_final, resultats_exemple, bilans_intermediaires
    )


if __name__ == "__main__":
    main()
