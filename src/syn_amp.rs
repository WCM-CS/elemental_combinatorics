

use crate::constants::*;

#[repr(u8)]
#[derive(Debug, PartialEq)]
pub enum ElementType {
    Fire = FIRE,
    Water = WATER,
    Air = AIR,
    Earth = EARTH
}

impl ElementType {

    #[inline(always)]
    pub fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            FIRE => Self::Fire,
            WATER => Self::Water,
            AIR => Self::Air,
            EARTH => Self::Earth,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }
}



#[repr(u16)]
#[derive(Debug, PartialEq)]
pub enum SynAmp {
    MaxSyn = MAX_SYN,
    
    
    FireMaxAmp = FIRE_MAX_AMP,
    WaterMaxAmp = WATER_MAX_AMP,
    AirMaxAmp = AIR_MAX_AMP,
    EarthMaxAmp = EARTH_MAX_AMP,


    FireWaterDuo = FIRE_WATER_DUO,
    FireAirDuo = FIRE_AIR_DUO,
    FireEarthDuo = FIRE_EARTH_DUO,
    WaterAirDuo = WATER_AIR_DUO,
    WaterEarthDuo = WATER_EARTH_DUO,
    AirEarthDuo = AIR_EARTH_DUO,


    FireLeadWater = FIRE_LEAD_WATER,
    FireLeadAir = FIRE_LEAD_AIR,
    FireLeadEarth = FIRE_LEAD_EARTH,

    WaterLeadFire = WATER_LEAD_FIRE,
    WaterLeadAir = WATER_LEAD_AIR,
    WaterLeadEarth = WATER_LEAD_EARTH,
    
    AirLeadFire = AIR_LEAD_FIRE,
    AirLeadWater = AIR_LEAD_WATER,
    AirLeadEarth = AIR_LEAD_EARTH,

    EarthLeadFire = EARTH_LEAD_FIRE,
    EarthLeadWater = EARTH_LEAD_WATER,
    EarthLeadAir = EARTH_LEAD_AIR,


    FireTriadWA = FIRE_TRIAD_W_A,
    FireTriadWE = FIRE_TRIAD_W_E,
    FireTriadAE = FIRE_TRIAD_A_E,

    WaterTriadFA = WATER_TRIAD_F_A,
    WaterTriadFE = WATER_TRIAD_F_E,
    WaterTriadAE = WATER_TRIAD_A_E,

    AirTriadFW = AIR_TRIAD_F_W,
    AirTriadFE = AIR_TRIAD_F_E,
    AirTriadWE = AIR_TRIAD_W_E,

    EarthTriadFW = EARTH_TRIAD_F_W,
    EarthTriadFA = EARTH_TRIAD_F_A,
    EarthTriadWA = EARTH_TRIAD_W_A,

}



impl SynAmp {
    #[inline(always)]
    pub fn from_signature(signature: u16) -> Self {
        match signature {
            // MAX SYNERGY
            MAX_SYN => Self::MaxSyn,


            // MAX AMPLIFICATION
            FIRE_MAX_AMP => Self::FireMaxAmp,
            WATER_MAX_AMP => Self::WaterMaxAmp,
            AIR_MAX_AMP => Self::AirMaxAmp,
            EARTH_MAX_AMP => Self::EarthMaxAmp,

            // DUOS
            FIRE_WATER_DUO => Self::FireWaterDuo,
            FIRE_AIR_DUO => Self::FireAirDuo,
            FIRE_EARTH_DUO => Self::FireEarthDuo,
            WATER_AIR_DUO => Self::WaterAirDuo,
            WATER_EARTH_DUO => Self::WaterEarthDuo,
            AIR_EARTH_DUO => Self::AirEarthDuo,

            // 3 + 1
            FIRE_LEAD_WATER => Self::FireLeadWater,
            FIRE_LEAD_AIR => Self::FireLeadAir,
            FIRE_LEAD_EARTH => Self::FireLeadEarth,
            WATER_LEAD_FIRE => Self::WaterLeadFire,
            WATER_LEAD_AIR => Self::WaterLeadAir,
            WATER_LEAD_EARTH => Self::WaterLeadEarth,
            AIR_LEAD_FIRE => Self::AirLeadFire,
            AIR_LEAD_WATER => Self::AirLeadWater,
            AIR_LEAD_EARTH => Self::AirLeadEarth,
            EARTH_LEAD_FIRE => Self::EarthLeadFire,
            EARTH_LEAD_WATER => Self::EarthLeadWater,
            EARTH_LEAD_AIR => Self::EarthLeadAir,

            // 2 + 1 + 1
            FIRE_TRIAD_W_A => Self::FireTriadWA,
            FIRE_TRIAD_W_E => Self::FireTriadWE,
            FIRE_TRIAD_A_E => Self::FireTriadAE,
            WATER_TRIAD_F_A => Self::WaterTriadFA,
            WATER_TRIAD_F_E => Self::WaterTriadFE,
            WATER_TRIAD_A_E => Self::WaterTriadAE,
            AIR_TRIAD_F_W => Self::AirTriadFW,
            AIR_TRIAD_F_E => Self::AirTriadFE,
            AIR_TRIAD_W_E => Self::AirTriadWE,
            EARTH_TRIAD_F_W => Self::EarthTriadFW,
            EARTH_TRIAD_F_A => Self::EarthTriadFA,
            EARTH_TRIAD_W_A => Self::EarthTriadWA,

            _ => unsafe { core::hint::unreachable_unchecked() }
        }
    }




    // pub fn get_stats(&self) -> TeamOutput {



        
    // }


}






