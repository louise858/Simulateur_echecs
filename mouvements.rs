enum Piece {
    Vide,
    Pion,
    Cavalier,
    Tour,
    Fou,
    Reine,
    Roi
}

pub struct Case {
    valeur: Piece,
    couleur: i8 // 0 si vide, 1 pour blanc, -1 pour noir
}

pub struct Board {
    cases: [[Case;8];8],
    tour: i8 
}

pub fn pion (grille : &mut Board, x : i8, y : i8) -> Vec<Board> {
    let mut possibles = Vec::new();
    if x == (7 - 5 * couleur)/2 && grille.cases[x + couleur][y].valeur == Piece::Vide && grille.cases[x+2 * couleur][y].valeur == Piece::Vide {
        g = grille.cases.clone();
        g[x+2*couleur][y] = Case {valeur : Piece::Pion, couleur : couleur};
        g[x][y] = Case {valeur : Piece::Vide, couleur : grille.tour};
        possibles.push(Board { cases: g, tour: -grille.tour });
    }
    else if 0 < y && y < 7 && grille.cases[y+couleur][x].valeur == Piece::Vide {
        g = grille.cases.clone();
        g[x+couleur][y] = Case {valeur : Piece::Pion, couleur : grille.tour};
        g[x][y] = Case {valeur : Piece::Vide, couleur : grille.tour};
        possibles.push(Board { cases: g, tour: -grille.tour });
    }
    possibles
}

pub fn cavalier (grille : &mut Board, x : usize, y : usize) -> Vec<Board> {
    let mut possibles = Vec::new();
    let mouvements = [(2,1),(2,-1),(-2,1),(-2,-1),(1,2),(1,-2),(-1,2),(-1,-2)];
    for (dx,dy) in mouvements.iter() {
        let new_x = x + dx;
        let new_y = y+ dy;
        if new_x >= 0 && new_x < 8 && new_y >= 0 && new_y < 8 {
            if grille.cases[new_x][new_y].valeur != grille.tour {
                let mut g = grille.cases.clone();
                g[new_x][new_y] = Case {valeur : Piece::Cavalier, couleur : grille.tour};
                g[x][y] = Case {valeur : Piece::Vide, couleur : 0};
                possibles.push(Board { cases: g, tour: -grille.tour });
            }
        }
    }
    possibles
}