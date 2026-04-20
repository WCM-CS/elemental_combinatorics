#[cfg(test)]

mod tests {
    use elemental_combinatorics::{arena::Arena, syn_amp::SynAmp, team::TeamState};




    #[test]
    fn element_type_check() {

        // AVATAR ( 1 + 1 + 1 + 1 )
        assert_eq!(TeamState { team_state: 0b00_01_10_11 }.return_team_signature(), SynAmp::MaxSyn);

        // MONOS ( 4 )
        assert_eq!(TeamState { team_state: 0b00_00_00_00 }.return_team_signature(), SynAmp::FireMaxAmp);
        assert_eq!(TeamState { team_state: 0b01_01_01_01 }.return_team_signature(), SynAmp::WaterMaxAmp);
        assert_eq!(TeamState { team_state: 0b10_10_10_10 }.return_team_signature(), SynAmp::AirMaxAmp);
        assert_eq!(TeamState { team_state: 0b11_11_11_11 }.return_team_signature(), SynAmp::EarthMaxAmp);
    
    
        // DUOS ( 2 + 2 )
        assert_eq!(TeamState { team_state: 0b00_00_01_01 }.return_team_signature(), SynAmp::FireWaterDuo);
        assert_eq!(TeamState { team_state: 0b00_00_10_10 }.return_team_signature(), SynAmp::FireAirDuo);
        assert_eq!(TeamState { team_state: 0b00_00_11_11 }.return_team_signature(), SynAmp::FireEarthDuo);
        assert_eq!(TeamState { team_state: 0b01_01_10_10 }.return_team_signature(), SynAmp::WaterAirDuo);
        assert_eq!(TeamState { team_state: 0b01_01_11_11 }.return_team_signature(), SynAmp::WaterEarthDuo);
        assert_eq!(TeamState { team_state: 0b10_10_11_11 }.return_team_signature(), SynAmp::AirEarthDuo);
   
   
   
   
   
        // LEADS ( 3 + 1 )
        // Fire Leads
        assert_eq!(TeamState { team_state: 0b00_00_00_01 }.return_team_signature(), SynAmp::FireLeadWater);
        assert_eq!(TeamState { team_state: 0b00_00_00_10 }.return_team_signature(), SynAmp::FireLeadAir);
        assert_eq!(TeamState { team_state: 0b00_00_00_11 }.return_team_signature(), SynAmp::FireLeadEarth);

        // Water Leads
        assert_eq!(TeamState { team_state: 0b01_01_01_00 }.return_team_signature(), SynAmp::WaterLeadFire);
        assert_eq!(TeamState { team_state: 0b01_01_01_10 }.return_team_signature(), SynAmp::WaterLeadAir);
        assert_eq!(TeamState { team_state: 0b01_01_01_11 }.return_team_signature(), SynAmp::WaterLeadEarth);

        // Air Leads
        assert_eq!(TeamState { team_state: 0b10_10_10_00 }.return_team_signature(), SynAmp::AirLeadFire);
        assert_eq!(TeamState { team_state: 0b10_10_10_01 }.return_team_signature(), SynAmp::AirLeadWater);
        assert_eq!(TeamState { team_state: 0b10_10_10_11 }.return_team_signature(), SynAmp::AirLeadEarth);

        // Earth Leads
        assert_eq!(TeamState { team_state: 0b11_11_11_00 }.return_team_signature(), SynAmp::EarthLeadFire);
        assert_eq!(TeamState { team_state: 0b11_11_11_01 }.return_team_signature(), SynAmp::EarthLeadWater);
        assert_eq!(TeamState { team_state: 0b11_11_11_10 }.return_team_signature(), SynAmp::EarthLeadAir);
   
   
        // TRIADS ( 2 + 1 + 1 )
        // Fire Centric
        assert_eq!(TeamState { team_state: 0b00_00_01_10 }.return_team_signature(), SynAmp::FireTriadWA);
        assert_eq!(TeamState { team_state: 0b00_00_01_11 }.return_team_signature(), SynAmp::FireTriadWE);
        assert_eq!(TeamState { team_state: 0b00_00_10_11 }.return_team_signature(), SynAmp::FireTriadAE);

        // Water Centric
        assert_eq!(TeamState { team_state: 0b01_01_00_10 }.return_team_signature(), SynAmp::WaterTriadFA);
        assert_eq!(TeamState { team_state: 0b01_01_00_11 }.return_team_signature(), SynAmp::WaterTriadFE);
        assert_eq!(TeamState { team_state: 0b01_01_10_11 }.return_team_signature(), SynAmp::WaterTriadAE);

        // Air Centric
        assert_eq!(TeamState { team_state: 0b10_10_00_01 }.return_team_signature(), SynAmp::AirTriadFW);
        assert_eq!(TeamState { team_state: 0b10_10_00_11 }.return_team_signature(), SynAmp::AirTriadFE);
        assert_eq!(TeamState { team_state: 0b10_10_01_11 }.return_team_signature(), SynAmp::AirTriadWE);

        // Earth Centric
        assert_eq!(TeamState { team_state: 0b11_11_00_01 }.return_team_signature(), SynAmp::EarthTriadFW);
        assert_eq!(TeamState { team_state: 0b11_11_00_10 }.return_team_signature(), SynAmp::EarthTriadFA);
        assert_eq!(TeamState { team_state: 0b11_11_01_10 }.return_team_signature(), SynAmp::EarthTriadWA);

    }


    #[test]
    pub fn battle_test() {
        let team_a = TeamState::new(0b11_11_11_11); // earth max 
        let team_b = TeamState::new(0b00_00_00_00); // fire max
        let a = Arena::new(team_a, team_b);

        a.battle();



        //let (s_a, s_b, old_count_a, old_count_b, new_count_a, new_count_b) = a.battle();

        //println!("{:?}, {:?}, {:?}, {:?}, {:?}, {:?}", s_a, s_b, old_count_a, old_count_b, new_count_a, new_count_b)

    }


}