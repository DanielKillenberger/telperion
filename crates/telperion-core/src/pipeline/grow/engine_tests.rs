use super::*;
use crate::presets::Preset;

/// A forest waits between years with hundreds of sessions: each holds its
/// living tree and nothing of the year it worked through.
#[test]
fn a_session_between_years_holds_only_its_living_tree() {
    let traits = Preset::NorwaySpruce.parameters().traits.to_traits();
    let mut session = GrowthSession::begin(traits, ModelConstants::default(), 7);
    let mut shed = 0;
    for age in 1..=30 {
        let before = session.arena.segs.len();
        session.grow_to(age);
        let segs = &session.arena.segs;
        assert!(segs.iter().all(Segment::alive), "dead wood at {age}");
        // Room for what the year shed is taken up by the next year's shoots.
        let spare = segs.capacity() - segs.len();
        assert!(spare <= before / 4 + 4, "{spare} spare at {age}");
        shed += usize::from(spare > 0);
        assert_eq!(session.strain.len(), segs.len());
        assert_eq!(session.deposits.capacity(), 0);
        assert_eq!(session.solver_scratch.sections.t_final.capacity(), 0);
        assert_eq!(session.light_scratch.density.capacity(), 0);
        assert_eq!(session.sag_scratch.w_local.capacity(), 0);
    }
    assert!(shed > 0, "no year shed a segment");
}

/// Creep that found no memory is made up for by the next call: it bends the
/// year's own tree by the year's own traits, so the tree is the one no
/// shortage ever met.
#[test]
fn a_year_whose_creep_ran_out_of_memory_ends_as_any_other() {
    let traits = Preset::OregonWhiteOak.parameters().traits.to_traits();
    let wood = |s: &GrowthSession| format!("{:?}{:?}", s.arena.segs, s.strain);
    let grown = |short: bool| {
        let mut session = GrowthSession::begin(traits, ModelConstants::default(), 7);
        session.grow_to(11);
        if short {
            session.commit_year().unwrap();
            let (year, before) = (session.pending_creep.unwrap(), wood(&session));
            assert_ne!(year.apical_control, session.traits.apical_control);
            session.grow_to(12);
            assert!(wood(&session) != before, "the creep moved nothing");
        }
        session.grow_to(14);
        wood(&session)
    };
    assert!(grown(true) == grown(false));
}
