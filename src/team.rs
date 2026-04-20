use crate::syn_amp::{ElementType, SynAmp};




pub struct TeamState {
    // [ player1_2bits | player2_2bits | player3_2bits | player4_2bits ]
    pub team_state: u8, // 1 Byte 
}


impl TeamState {

    pub fn new(team_state: u8) -> Self { Self { team_state } }

    #[inline(always)]
    pub fn return_player1_type(&self) -> ElementType {
        ElementType::from_bits(self.team_state >> 6)
    }

    #[inline(always)]
    pub fn return_player2_type(&self) -> ElementType {
        ElementType::from_bits(self.team_state >> 4)
    }

    #[inline(always)]
    pub fn return_player3_type(&self) -> ElementType {
        ElementType::from_bits(self.team_state >> 2)
    }

    #[inline(always)]
    pub fn return_player4_type(&self) -> ElementType {
        ElementType::from_bits(self.team_state)
    }

    /// Uses teams state to derive the signature and return the Syngergy/Amplification combination.
    #[inline(always)]
    pub fn return_team_signature(&self) -> SynAmp {
        let counts = self.return_counter_array();
        let signature = self.calculate_signature(counts);

        SynAmp::from_signature(signature)
    }

    #[inline(always)]
    pub fn return_team_signature_with_counter(&self) -> (SynAmp, [usize; 4]) {
        let counts = self.return_counter_array();
        let signature = self.calculate_signature(counts);

        (SynAmp::from_signature(signature), counts)
    }


    #[inline(always)]
    pub fn return_counter_array(&self) -> [usize; 4] {
        let mut counts = [0usize; 4];
        
        counts[self.return_player1_type() as usize] += 1;
        counts[self.return_player2_type() as usize] += 1;
        counts[self.return_player3_type() as usize] += 1;
        counts[self.return_player4_type() as usize] += 1;
    
        counts
    }

    #[inline(always)]
    pub fn calculate_signature(&self, counts: [usize; 4]) -> u16 {
        let mut signature: u16 = 0;

        if counts[0] > 0 { signature |= 1 << (12 + (counts[0] - 1)); } // Lane 0: Fire (3-0)*4 = 12
        if counts[1] > 0 { signature |= 1 << (8 + (counts[1] - 1)); } // Lane 1: Water (3-1)*4 = 8
        if counts[2] > 0 { signature |= 1 << (4 + (counts[2] - 1)); } // Lane 2: Air (3-2)*4 = 4
        if counts[3] > 0 { signature |= 1 << (0 + (counts[3] - 1)); } // Lane 3: Earth (3-3)*4 = 0

        signature
    }

    

}





/*

base stats for the team

400 hp
400 damage



Fire Damage Mult: constant damage multiplier

    400 * 1.2^1 = 480
    400 * 1.2^2 = 576
    400 * 1.2^3 = 691.2
    400 * 1.2^4 = 829.44


Air critical mult: randomness this is justa  upper bound


Water: Damage reduction multipler: randomness like crit


Earth: HP multiplier constant 
    400 * 1.2^1 = 480
    400 * 1.2^2 = 576
    400 * 1.2^3 = 691.2
    400 * 1.2^4 = 829.44



*/



#[derive(Debug)]
pub struct TeamOutput {
    pub dmg: u16,
    pub hp: u16,
    pub syn_amp: SynAmp
}

impl TeamOutput {
    const ELEMENTAL_SCALING: [f32; 5] = [1.0, 1.2, 1.44, 1.728, 2.0736];

    pub fn new(state: SynAmp) -> Self {
        Self {
            dmg: BASE_TEAM_DMG,
            hp: BASE_TEAM_HP,
            syn_amp: state,
        }
    }

    pub fn fire_mult(&mut self, count: usize) {
        let dmg = BASE_TEAM_DMG as f32 * Self::ELEMENTAL_SCALING[count.min(4)];
        self.dmg = dmg as u16;
    }

    pub fn earth_mult(&mut self, count: usize) {
        let hp = BASE_TEAM_HP as f32 * Self::ELEMENTAL_SCALING[count.min(4)];
        self.hp = hp as u16;
    }

    pub fn air_crit(&mut self, _count: usize) {
        //let crit = self.dmg

        /*

            dmg * (1 + crit dmg %)



            1 + 
        
        
        
         */
    }




}


const BASE_TEAM_DMG: u16 = 400;
const BASE_TEAM_HP: u16 = 400;




