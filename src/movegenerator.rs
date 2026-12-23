//bitboards for afile and hfile
pub const bbafile: u64 = 72340172838076673;
pub const bbhfile: u64 = 9259542123273814144;
pub const bbgfile: u64 = 4629771061636907072;
pub const bbbfile: u64 = 144680345676153346;
pub const bb8rank: u64 = 18374686479671623680;
pub const bb1rank: u64 = 255;
pub const not1rank: u64 = !bb1rank;
pub const not8rank: u64 = !bb8rank;
pub const notafile: u64 = !bbafile;
pub const nothfile: u64 = !bbhfile;
pub const bbabfile: u64 = bbafile | bbbfile;
pub const bbghfile: u64 = bbgfile | bbhfile;
pub const notabfile: u64 = !bbabfile;
pub const notghfile: u64 = !bbghfile;
pub const notdlborder: u64 = not1rank & notafile;
pub const notdrborder: u64 = not1rank & nothfile;
pub const noturborder: u64 = not8rank & nothfile;
pub const notulborder: u64 = not1rank & nothfile;
pub const mvs_since_kngmv: u64 = 0;

pub fn kingmoves(kingpos: u64, ownside: u64) -> u64 {
    let kingpos_clip_file_h = kingpos & &nothfile;
    let kingpos_clip_file_a = kingpos & &notafile;

    let spot_1: u64 = kingpos_clip_file_a << 7;
    let spot_2: u64 = kingpos << 6;
    let spot_3: u64 = kingpos_clip_file_h << 5;
    let spot_4: u64 = kingpos_clip_file_h << 1;
    let spot_5: u64 = kingpos_clip_file_h >> 7;
    let spot_6: u64 = kingpos >> 8;
    let spot_7: u64 = kingpos_clip_file_a >> 9;
    let spot_8: u64 = kingpos_clip_file_a >> 1;
    
    let king_moves: u64 = spot_1 | spot_2 | spot_3 | spot_4 | spot_5 | spot_6 | spot_7 | spot_8;

    let king_valid: u64 = king_moves & !ownside;

    king_valid
}

pub fn knightmoves(knpos: u64, ownside: u64) -> u64 {
    let knpos_clip_fileab = knpos & &notabfile;
    let knpos_clip_filegh = knpos & &notghfile;
    let knpos_clip_filea = knpos & &notafile;
    let knpos_clip_fileh = knpos & &nothfile;

    let spot_1: u64 = knpos_clip_fileab << 6;
    let spot_2: u64 = knpos_clip_filea << 15;
    let spot_3: u64 = knpos_clip_fileh << 17;
    let spot_4: u64 = knpos_clip_filegh << 10;
    let spot_5: u64 = knpos_clip_filegh >> 6;
    let spot_6: u64 = knpos_clip_fileh >> 15;
    let spot_7: u64 = knpos_clip_filea >> 17;
    let spot_8: u64 = knpos_clip_fileab >> 10;

    let posmov: u64 = spot_1 | spot_2 | spot_3 | spot_4 | spot_5 | spot_6 | spot_7 | spot_8;
    let knight_valid = posmov & !ownside;
    
    knight_valid
}

pub fn wpawnmv(pawnpos: u64, bpieces: u64, ownside: u64) -> u64 {
    let mask_rank_3: u64 = 16711680;
    let wpawn_one_step: u64 = pawnpos << 8;
    let wpawn_two_step: u64 = (wpawn_one_step & mask_rank_3) << 8;
    let wpawn_valid = wpawn_one_step | wpawn_two_step; 
    let wpawn_left_attack = (pawnpos & &notafile) << 7;
    let wpawn_right_attack = (pawnpos & &nothfile) << 9;
    let wpawn_attacks = wpawn_left_attack | wpawn_right_attack;
    let wpawn_valid_attacks = wpawn_attacks & bpieces;
    let wpawn_valid = wpawn_valid | wpawn_valid_attacks;
    let wpawn_valid = wpawn_valid & !ownside;
    wpawn_valid
}

pub fn bpawnmv(pawnpos: u64, wpieces: u64, ownside: u64) -> u64 {
    let mask_rank_7: u64 = 71776119061217280;
    let bpawn_one_step: u64 = pawnpos >> 8;
    let bpawn_two_step: u64 = (bpawn_one_step & mask_rank_7) >> 8;
    let bpawn_valid = bpawn_one_step | bpawn_two_step;
    let bpawn_left_attack = (pawnpos & &notafile) >> 9;
    let bpawn_right_attack = (pawnpos & &nothfile) >> 7;
    let bpawn_attacks = bpawn_left_attack | bpawn_right_attack;
    let bpawn_valid_attacks = bpawn_attacks & wpieces;
    let bpawn_valid = bpawn_valid | bpawn_valid_attacks;
    let bpawn_valid = bpawn_valid & !ownside;
    bpawn_valid
}

pub fn rookmv(rookpos: u64, apieces: u64, oside: u64) -> u64 {
    let mut mask: u64 = 18374686479671623680;
    let row: u64 = loop {
        if mask & rookpos == 0 {
            mask = mask >> 8;
        } else {
            break mask;
            //println!("{}", mask);
        }
    };

    let mut mask: u64 = 9259542123273814144;
    let column: u64 = loop {
        if mask & rookpos != 0 {
            break mask;
        } else {
            mask = mask >> 1;
        }
    };

    let mut upmv: u64 = 0;
    let mut rookshift: u64 = rookpos;
    let rookshiftup: u64 = loop {
        if (rookshift & &not8rank) == 0 {
            break upmv;
        }
        else if (rookshift << 8) ^ (apieces & column) != 0 {
            rookshift = rookshift << 8;
            upmv = upmv | rookshift;
        }else if (rookshift << 8) ^ (oside & column) == 0{ 
            rookshift = rookshift << 8;
            upmv = upmv | rookshift;
            break upmv;
        } else {
            break upmv;
        }
    };

    let mut downmv: u64 = 0;
    rookshift = rookpos;
    let rookshiftdown: u64 = loop {
        if (rookshift & &not8rank) == 0 {
            break downmv;
        }
        else if (rookshift >> 8) ^ (apieces & column) != 0 {
            rookshift = rookshift >> 8;
            downmv = downmv | rookshift;
        } else if (rookshift >> 8) ^ (oside & column) == 0{ 
            rookshift = rookshift >> 8;
            downmv = downmv | rookshift;
            break downmv;
        } else {
            break downmv;
        }
    };

    let mut rtmv: u64 = 0;
    rookshift = rookpos;
    let rookshiftrt: u64 = loop {
        if (rookshift & &nothfile) == 0 {
            break rtmv;
        }
        else if (rookshift << 1) ^ (apieces & row) != 0 {
            rookshift = rookshift << 1;
            rtmv = rtmv | rookshift;
        } else if (rookshift << 1) ^ (oside & row) == 0{ 
            rookshift = rookshift << 1;
            rtmv = rtmv | rookshift;
            break rtmv;
        } else {
            break rtmv;
        }
    };

    let mut lftmv: u64 = 0;
    rookshift = rookpos;
    let rookshiftlft: u64 = loop {
        if (rookshift & &notafile) == 0 {
            break lftmv;
        }
        else if (rookshift >> 1) ^ (apieces & row) != 0 {
            rookshift = rookshift >> 1;
            lftmv = lftmv | rookshift;
        } 
        else if (rookshift >> 1) ^ (oside & row) == 0{ 
            rookshift = rookshift >> 1;
            lftmv = lftmv | rookshift;
            break lftmv;
        } else {
            break lftmv;
        }
    };
    let posmov: u64 = rookshiftup | rookshiftdown | rookshiftlft | rookshiftrt;
    posmov
}

pub fn bishmv(bishpos: u64, apieces: u64) -> u64{
    let ur: u64 = 0;
    let bishshift: u64 = bishpos;
    while (bishshift & &noturborder) != 0{
        if (bishshift << 9) ^ apieces != 0 {
            let ur = ur | (bishshift << 9);
            let bishshift = bishshift << 9;
        } else {
            break;
        }
    }
    let dr: u64 = 0;
    let bishshift: u64 = bishpos;
    while (bishshift & &notdrborder) != 0{
        if (bishshift >> 7) ^ apieces != 0 {
            let dr = dr | (bishshift >> 7);
            let bishshift = bishshift >> 7;
        }else {
            break;
        }
    }

    let dl: u64 = 0;
    let bishshift: u64 = bishpos;
    while (bishshift & &notdlborder) != 0{
        if (bishshift >> 9) ^ apieces != 0 {
            let dl = dl | (bishshift >> 9);
            let bishshift = bishshift >> 9;
        }else {
            break;
        }
    }

    let ul: u64 = 0;
    let bishshift: u64 = bishpos;
    while (bishshift & &notulborder) != 0{
        if (bishshift << 7) ^ apieces != 0 {
            let ul = ul | (bishshift << 7);
            let bishshift = bishshift << 7;
        }else {
            break;
        }
    }

    let posmov: u64 = ur | ul | dr | dl;
    posmov
}

pub fn queenmv(qnpos: u64, apieces: u64, oside: u64) -> u64{
    let straights: u64 = rookmv(qnpos, apieces, oside);
    let diags: u64 = bishmv(qnpos, apieces);
    let posmov: u64 = straights | diags;
    posmov
}

pub fn make_move(piece_type: &str, mut bb: u64, pos_mov: u64, mut castling_rights: u8, side: bool) -> (u64, u8) {
    if piece_type == "king" && side == true{
        castling_rights = 0b00111111 & castling_rights;
        let bb = bb ^ pos_mov;
    }else if piece_type == "king" && side == false{
        castling_rights = 0b11111100 & castling_rights;
        let bb = bb ^ pos_mov;
    } else if piece_type == "queen_rook" && side == true {
        castling_rights = 0b01111111 & castling_rights;
        let bb = bb ^ pos_mov;
    } else if piece_type == "queen_rook" && side == false{
        castling_rights = 0b11111101 & castling_rights;
        let bb = bb ^ pos_mov;
    }else if piece_type == "king_rook" && side == true {
        castling_rights = 0b10111111; & castling_rights;
        let bb = bb ^ pos_mov;
    } else if piece_type == "king_rook" && side == false {
        castling_rights = 0b11111110 & castling_rights;
        let bb = bb ^ pos_mov;
    }else {
        bb = bb ^ pos_mov;
    }

    (bb, castling_rights)
}

pub fn unmake_move(prev_bb:u64, curr_bb: u64, prev_castling_rights: u8) -> (u64, u8) {
    let bb = prev_bb;
    (bb, prev_castling_rights)
}