use Board;
use Case;
use Piece;

pub fn pion (grille : &mut Board, x : i8, y : i8) -> Vec<Board> {
    let mut possibles = Vec::new();
    let x_u = x as usize;
    let y_u = y as usize;
    if x == (7 - 5 * grille.tour)/2 && grille.cases[(x + grille.tour) as usize][y_u].valeur == Piece::Vide && grille.cases[(x+2 * grille.tour) as usize][y_u].valeur == Piece::Vide {
        let mut g = grille.cases.clone();
        g[(x+2*grille.tour) as usize][y_u] = Case {valeur : Piece::Pion, couleur : grille.tour};
        g[x_u][y_u] = Case {valeur : Piece::Vide, couleur : grille.tour};
        possibles.push(Board { cases: g, tour: -grille.tour });
    }
    if 0 < x && x < 7 && grille.cases[(x+grille.tour) as usize][y_u].valeur == Piece::Vide {
        let mut g = grille.cases.clone();
        g[(x+grille.tour) as usize][y_u] = Case {valeur : Piece::Pion, couleur : grille.tour};
        g[x_u][y_u] = Case {valeur : Piece::Vide, couleur : grille.tour};
        possibles.push(Board { cases: g, tour: -grille.tour });
    }
    possibles
}

pub fn cavalier (grille : &mut Board, x : i8, y : i8) -> Vec<Board> {
    let mut possibles = Vec::new();
    let mouvements: [(i8, i8); 8] = [(2,1),(2,-1),(-2,1),(-2,-1),(1,2),(1,-2),(-1,2),(-1,-2)];
    for (dx,dy) in mouvements.iter() {
        let new_x = x + *dx;
        let new_y = y+ *dy;
        if new_x >= 0 && new_x < 8 && new_y >= 0 && new_y < 8 {
            let new_x_u = new_x as usize;
            let new_y_u = new_y as usize;
            if grille.cases[new_x_u][new_y_u].couleur != grille.tour {
                let mut g = grille.cases.clone();
                g[new_x_u][new_y_u] = Case {valeur : Piece::Cavalier, couleur : grille.tour};
                g[x as usize][y as usize] = Case {valeur : Piece::Vide, couleur : 0};
                possibles.push(Board { cases: g, tour: -grille.tour });
            }
        }
    }
    possibles
}
