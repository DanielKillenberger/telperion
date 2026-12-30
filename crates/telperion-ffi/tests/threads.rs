//! The threads for baking and cutting are started once a process, so this
//! stands alone in its file.
use telperion_ffi::{telperion_start_threads, TelperionStatus};

#[test]
fn threads_are_started_once_and_as_many_as_asked() {
    assert_eq!(telperion_start_threads(0), TelperionStatus::ErrInvalidArg);
    assert_eq!(telperion_start_threads(2), TelperionStatus::Ok);
    assert_eq!(rayon::current_num_threads(), 2);
    assert_eq!(telperion_start_threads(3), TelperionStatus::ErrInvalidArg);
}
