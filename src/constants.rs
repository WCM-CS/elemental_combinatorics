

/// Fire element
pub const FIRE: u8 = 0b00;

/// Water element
pub const WATER: u8 = 0b01;

/// Air element
pub const AIR: u8 = 0b10;

/// Earth element
pub const EARTH: u8 = 0b11;


pub const F: usize = FIRE as usize;
pub const W: usize = WATER as usize;
pub const A: usize = AIR as usize;
pub const E: usize = EARTH as usize;



/*
matrix for combinations 

Amplification, [Fire Water Air Earth]

1, [X X X X]
2, [X X X X]
3, [X X X X]
4, [X X X X]


35 * 2 = 70 Bytes of data for the combinations 


*/

// --------

/// Max Synergy
/// Byte Segment h  : Representation [0001 0001 0001 0001]
/// 
/// Bit Matrix
/// 1111
/// 0000
/// 0000
/// 0000
pub const MAX_SYN: u16 = 0x01111;

// --------

/// Fire Max Amp
/// Byte: Representation [1000 0000 0000 0000]
/// 
/// Bit Matrix
/// 0000
/// 0000
/// 0000
/// 1000
pub const FIRE_MAX_AMP: u16 = 0x8000;

/// Water Max Amp
/// Byte: Representation [0000 1000 0000 0000]
/// 
/// Bit Matrix
/// 0000
/// 0000
/// 0000
/// 0100
pub const WATER_MAX_AMP: u16 = 0x0800;

/// Air Max Amp
/// Byte: Representation [0000 0000 1000 0000]
/// 
/// Bit Matrix
/// 0000
/// 0000
/// 0000
/// 0010
pub const AIR_MAX_AMP: u16 = 0x0080;


/// Earth Max Amp
/// Byte: Representation [0000 0000 0000 1000]
/// 
/// Bit Matrix
/// 0000
/// 0000
/// 0000
/// 0001
pub const EARTH_MAX_AMP: u16 = 0x0008;

// -------


/// Fire + Water Duo
/// Byte: [0010 0010 0000 0000]
/// 
/// Bit Matrix
/// 0000
/// 1100
/// 0000
/// 0000
pub const FIRE_WATER_DUO: u16 = 0x2200;

/// Fire + Air Duo
/// Byte: [0010 0000 0010 0000]
/// 
/// Bit Matrix
/// 0000
/// 1010
/// 0000
/// 0000
pub const FIRE_AIR_DUO: u16 = 0x2020;

/// Fire + Earth Duo
/// Byte: [0010 0000 0000 0010]
/// 
/// Bit Matrix
/// 0000
/// 1001
/// 0000
/// 0000
pub const FIRE_EARTH_DUO: u16 = 0x2002;

/// Water + Air Duo
/// Byte: [0000 0010 0010 0000]
/// 
/// Bit Matrix
/// 0000
/// 0110
/// 0000
/// 0000
pub const WATER_AIR_DUO: u16 = 0x0220;

/// Water + Earth Duo
/// Byte: [0000 0010 0000 0010]
/// 
/// Bit Matrix
/// 0000
/// 0101
/// 0000
/// 0000
pub const WATER_EARTH_DUO: u16 = 0x0202;

/// Air + Earth Duo
/// Byte: [0000 0000 0010 0010]
/// 
/// Bit Matrix
/// 0000
/// 0011
/// 0000
/// 0000
pub const AIR_EARTH_DUO: u16 = 0x0022;

// --------

// --- Fire Leads ---

/// Fire(3) Water(1)
/// Byte: [0100 0001 0000 0000]
/// 0100 (1)
/// 0000 (2)
/// 1000 (3)
/// 0000 (4)
pub const FIRE_LEAD_WATER: u16 = 0x4100;

/// Fire(3) Air(1)
/// Byte: [0100 0000 0001 0000]
/// 0010 (1)
/// 0000 (2)
/// 1000 (3)
/// 0000 (4)
pub const FIRE_LEAD_AIR: u16 = 0x4010;

/// Fire(3) Earth(1)
/// Byte: [0100 0000 0000 0001]
/// 0001 (1)
/// 0000 (2)
/// 1000 (3)
/// 0000 (4)
pub const FIRE_LEAD_EARTH: u16 = 0x4001;

// --- Water Leads ---

/// Water(3) Fire(1)
/// Byte: [0001 0100 0000 0000]
/// 1000 (1)
/// 0000 (2)
/// 0100 (3)
/// 0000 (4)
pub const WATER_LEAD_FIRE: u16 = 0x1400;

/// Water(3) Air(1)
/// Byte: [0000 0100 0001 0000]
/// 0010 (1)
/// 0000 (2)
/// 0100 (3)
/// 0000 (4)
pub const WATER_LEAD_AIR: u16 = 0x0410;

/// Water(3) Earth(1)
/// Byte: [0000 0100 0000 0001]
/// 0001 (1)
/// 0000 (2)
/// 0100 (3)
/// 0000 (4)
pub const WATER_LEAD_EARTH: u16 = 0x0401;

// --- Air Leads ---

/// Air(3) Fire(1)
/// Byte: [0001 0000 0100 0000]
/// 1000 (1)
/// 0000 (2)
/// 0010 (3)
/// 0000 (4)
pub const AIR_LEAD_FIRE: u16 = 0x1040;

/// Air(3) Water(1)
/// Byte: [0000 0001 0100 0000]
/// 0100 (1)
/// 0000 (2)
/// 0010 (3)
/// 0000 (4)
pub const AIR_LEAD_WATER: u16 = 0x0140;

/// Air(3) Earth(1)
/// Byte: [0000 0000 0100 0001]
/// 0001 (1)
/// 0000 (2)
/// 0010 (3)
/// 0000 (4)
pub const AIR_LEAD_EARTH: u16 = 0x0041;

// --- Earth Leads ---

/// Earth(3) Fire(1)
/// Byte: [0001 0000 0000 0100]
/// 1000 (1)
/// 0000 (2)
/// 0001 (3)
/// 0000 (4)
pub const EARTH_LEAD_FIRE: u16 = 0x1004;

/// Earth(3) Water(1)
/// Byte: [0000 0001 0000 0100]
/// 0100 (1)
/// 0000 (2)
/// 0001 (3)
/// 0000 (4)
pub const EARTH_LEAD_WATER: u16 = 0x0104;

/// Earth(3) Air(1)
/// Byte: [0000 0000 0001 0100]
/// 0010 (1)
/// 0000 (2)
/// 0001 (3)
/// 0000 (4)
pub const EARTH_LEAD_AIR: u16 = 0x0014;

// --------


// --- Fire Centric Triads ---

/// Fire(2) Water(1) Air(1)
/// Byte: [0010 0001 0001 0000]
/// 0110 (1)
/// 1000 (2)
/// 0000
/// 0000
pub const FIRE_TRIAD_W_A: u16 = 0x2110;

/// Fire(2) Water(1) Earth(1)
/// Byte: [0010 0001 0000 0001]
/// 0101 (1)
/// 1000 (2)
/// 0000
/// 0000
pub const FIRE_TRIAD_W_E: u16 = 0x2101;

/// Fire(2) Air(1) Earth(1)
/// Byte: [0010 0000 0001 0001]
/// 0011 (1)
/// 1000 (2)
/// 0000
/// 0000
pub const FIRE_TRIAD_A_E: u16 = 0x2011;

// --- Water Centric Triads ---

/// Water(2) Fire(1) Air(1)
/// Byte: [0001 0010 0001 0000]
/// 1010 (1)
/// 0100 (2)
/// 0000
/// 0000
pub const WATER_TRIAD_F_A: u16 = 0x1210;

/// Water(2) Fire(1) Earth(1)
/// Byte: [0001 0010 0000 0001]
/// 1001 (1)
/// 0100 (2)
/// 0000
/// 0000
pub const WATER_TRIAD_F_E: u16 = 0x1201;

/// Water(2) Air(1) Earth(1)
/// Byte: [0000 0010 0001 0001]
/// 0011 (1)
/// 0100 (2)
/// 0000
/// 0000
pub const WATER_TRIAD_A_E: u16 = 0x0211;

// --- Air Centric Triads ---

/// Air(2) Fire(1) Water(1)
/// Byte: [0001 0001 0010 0000]
/// 1100 (1)
/// 0010 (2)
/// 0000
/// 0000
pub const AIR_TRIAD_F_W: u16 = 0x1120;

/// Air(2) Fire(1) Earth(1)
/// Byte: [0001 0000 0010 0001]
/// 1001 (1)
/// 0010 (2)
/// 0000
/// 0000
pub const AIR_TRIAD_F_E: u16 = 0x1021;

/// Air(2) Water(1) Earth(1)
/// Byte: [0000 0001 0010 0001]
/// 0101 (1)
/// 0010 (2)
/// 0000
/// 0000
pub const AIR_TRIAD_W_E: u16 = 0x0121;

// --- Earth Centric Triads ---

/// Earth(2) Fire(1) Water(1)
/// Byte: [0001 0001 0000 0010]
/// 1100 (1)
/// 0001 (2)
/// 0000
/// 0000
pub const EARTH_TRIAD_F_W: u16 = 0x1102;

/// Earth(2) Fire(1) Air(1)
/// Byte: [0001 0000 0001 0010]
/// 1010 (1)
/// 0001 (2)
/// 0000
/// 0000
pub const EARTH_TRIAD_F_A: u16 = 0x1012;

/// Earth(2) Water(1) Air(1)
/// Byte: [0000 0001 0001 0010]
/// 0110 (1)
/// 0001 (2)
/// 0000
/// 0000
pub const EARTH_TRIAD_W_A: u16 = 0x0112;

