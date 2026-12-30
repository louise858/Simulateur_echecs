#[derive(PartialEq, Clone, Copy)]
enum Piece {
    Vide,
    Pion,
    Cavalier,
    Tour,
    Fou,
    Reine,
    Roi
}

#[derive(Clone, Copy)]
struct Case {
    valeur: Piece,
    couleur: i8 // 0 si vide, 1 pour blanc, -1 pour noir
}

#[derive(Clone)]
struct Board {
    cases: [[Case;8];8],
    tour: i8 
}

mod initialisation;

use initialisation::grille_init;

mod mouvements;
use mouvements::{pion, cavalier};

fn issues (grille : &mut Board) -> Vec<Board>{
    let mut issues: Vec<Board>   = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            if grille.cases[i][j].couleur == grille.tour && grille.cases[i][j].valeur == Piece::Pion {
                issues.append(&mut pion(grille, i as i8, j as i8));
            }
            else if grille.cases[i][j].couleur == grille.tour && grille.cases[i][j].valeur == Piece::Cavalier {
                issues.append(&mut cavalier(grille, i as i8, j as i8));
            }
        }
    }
    issues
}

fn main() {
    let mut grille = grille_init();
    let mut deux_tours = Vec::new();
    let tour1 = issues(&mut grille);
    for b in tour1.iter() {
        deux_tours.append(&mut issues(&mut b.clone()));
        }
    
    println!("Il y a {} issues possibles après deux tours.", deux_tours.len());
}


