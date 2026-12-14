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


fn grille_init()->Board {
    let mut plateau = [[Case {valeur : Piece::Vide, couleur : 0}; 8]; 8];
    plateau[1]=[Case {valeur : Piece::Pion, couleur : 1}; 8];
    plateau[6]=[Case {valeur : Piece::Pion, couleur : -1}; 8];
    plateau[0]=[Case {valeur : Piece::Tour, couleur : 1},
                Case {valeur : Piece::Cavalier, couleur : 1},
                Case {valeur : Piece::Fou, couleur : 1},
                Case {valeur : Piece::Reine, couleur : 1},
                Case {valeur : Piece::Roi, couleur : 1},
                Case {valeur : Piece::Fou, couleur : 1},
                Case {valeur : Piece::Cavalier, couleur : 1},
                Case {valeur : Piece::Tour, couleur : 1}];
    plateau[7]=[Case {valeur : Piece::Tour, couleur : -1},
                Case {valeur : Piece::Cavalier, couleur : -1},
                Case {valeur : Piece::Fou, couleur : -1},
                Case {valeur : Piece::Reine, couleur : -1},
                Case {valeur : Piece::Roi, couleur : -1},
                Case {valeur : Piece::Fou, couleur : -1},
                Case {valeur : Piece::Cavalier, couleur : -1},
                Case {valeur : Piece::Tour, couleur : -1}];
    Board{ cases : plateau, tour : 1 }
}

fn pion (grille : &mut Board, x : i8, y : i8) -> Vec<Board> {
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

fn cavalier (grille : &mut Board, x : i8, y : i8) -> Vec<Board> {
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


