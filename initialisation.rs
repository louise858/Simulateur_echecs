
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


pub fn grille_init()->Board {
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

