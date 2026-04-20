
use crate::team::{TeamOutput, TeamState};

use crate::{Buffer, constants::*};
use libc::{STDOUT_FILENO, write};
use core::fmt::Write;


pub struct Arena {
    team_a: TeamState,
    team_b: TeamState,
}



impl Arena {
    pub fn new(team_a: TeamState, team_b: TeamState) -> Self {
        Self { team_a, team_b }
    }



    pub fn battle(&self) {
        // generate the teams base state & the initial counter
        let (team_state_a, team_a_counter) = self.team_a.return_team_signature_with_counter();
        let (team_state_b, team_b_counter) = self.team_b.return_team_signature_with_counter();

        // affinity reductions to ability counters
        let (updated_counter_a, updated_counter_b) = Self::apply_affinity_reductions(&team_a_counter, &team_b_counter);



        let mut team_a_stats = TeamOutput::new(team_state_a);
        let mut team_b_stats = TeamOutput::new(team_state_b);





        let mut buf = Buffer { data: [0; 512], pos: 0 };
        let _ = write!(buf, "Counters -> A: {:?}, B: {:?}\n", team_a_stats, team_b_stats);

        unsafe {
            write(STDOUT_FILENO, buf.data.as_ptr() as *const _, buf.pos);
        }

        

        // iterate over the updated counter and update the team stats
        // for i in updated_counter_a 
        team_a_stats.fire_mult(updated_counter_a[F]);
        team_b_stats.fire_mult(updated_counter_b[F]);

        team_a_stats.earth_mult(updated_counter_a[E]);
        team_b_stats.earth_mult(updated_counter_b[E]);


        let mut buf = Buffer { data: [0; 512], pos: 0 };
        let _ = write!(buf, "Counters -> A: {:?}, B: {:?}\n", team_a_stats, team_b_stats);

        unsafe {
            write(STDOUT_FILENO, buf.data.as_ptr() as *const _, buf.pos);
        }




        

       
        //crust_print("{:?}", team_a_stats);
        //write!(1, "team stats: {:?}, ", team_a_stats.dmg );
        

        // (team_state_a, team_state_b, team_a_counter, team_b_counter, updated_counter_a, updated_counter_b)

    }

    pub fn apply_affinity_reductions(team_a_counter: &[usize;4], team_b_counter: &[usize; 4]) -> ([usize;4], [usize; 4]) {
        let mut new_a = *team_a_counter;
        let mut new_b = *team_b_counter;
        
        new_a[F] = new_a[F].saturating_sub(team_b_counter[W]); // fire vs water
        new_a[W] = new_a[W].saturating_sub(team_b_counter[E]); // water vs earth
        new_a[A] = new_a[A].saturating_sub(team_b_counter[F]); // air vs fire
        new_a[E] = new_a[E].saturating_sub(team_b_counter[A]); // earth vs air
        
        new_b[F] = new_b[F].saturating_sub(team_a_counter[W]); // fire vs water
        new_b[W] = new_b[W].saturating_sub(team_a_counter[E]); // water vs earth
        new_b[A] = new_b[A].saturating_sub(team_a_counter[F]); // air vs fire
        new_b[E] = new_b[E].saturating_sub(team_a_counter[A]); // earth vs air

        (new_a, new_b)
    }











}