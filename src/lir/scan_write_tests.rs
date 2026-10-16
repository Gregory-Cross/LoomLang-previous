//! R12 real source-store WRITE guard components; every body is NOT RUN.
//! Direct kernel construction is not a source SCAN admission positive.
use super::*;
fn backing() -> (P0S2PreparedBacking,super::super::P0S2Token) {
    let profile=P0S1Profile {
        root_records:1,setup_request_bytes:P0S1Profile::setup_request(1).unwrap()+8,
        payload_request_bytes:16,initialization_words:2,terminal_records:1,
    };
    let mut backing=P0S2PreparedBacking::prepare(profile,&[P0S2BackingSpec::arena(2)]).unwrap();
    let token=backing.source_new_zero(2).unwrap();(backing,token)
}
#[test]
fn scan_r12_source_write_guard_has_one_commit_and_preserves_predecessor_on_guard_drop() {
    let (mut backing,token)=backing();
    {
        let store=backing.store.as_mut().unwrap();
        let guard=store.checked_source_write(token,0).unwrap();drop(guard);
        assert_eq!(store.s2_read(token,false,0).unwrap(),0);
    }
    let next=backing.source_write(token,0,37).unwrap();
    assert_eq!(next.ordinal(),token.ordinal());assert_eq!(next.generation(),token.generation()+1);
    assert_eq!(backing.source_read(next,false,0).unwrap(),37);
    assert_eq!(backing.source_read(token,false,0).unwrap_err(),P0S2Failure::StaleOwner);
    backing.source_release(next).unwrap();assert_eq!(backing.finish().live_roots,0);
}
#[test]
fn scan_r12_source_write_index_generation_and_live_loan_refusals_have_no_commit() {
    let (mut backing,token)=backing();let store=backing.store.as_mut().unwrap();
    for index in [-1,2] {
        assert_eq!(store.checked_source_write(token,index).err().unwrap(),P0S2Failure::Index);
        assert_eq!(store.s2_read(token,false,0).unwrap(),0);
    }
    let stale=super::super::P0S2Token::new(token.ordinal(),token.generation()+1);
    assert_eq!(store.checked_source_write(stale,0).err().unwrap(),P0S2Failure::StaleOwner);
    let root=unsafe {&mut *store.roots.as_ptr().add(token.ordinal() as usize)};
    root.s2_read_loans=1;
    assert_eq!(store.checked_source_write(token,0).err().unwrap(),P0S2Failure::NotExclusive);
    unsafe {(*store.roots.as_ptr().add(token.ordinal() as usize)).s2_read_loans=0;}
    assert_eq!(store.s2_read(token,false,0).unwrap(),0);
    backing.source_release(token).unwrap();assert_eq!(backing.finish().live_roots,0);
}
#[test]
fn scan_r12_source_write_generation_exhaustion_and_mode_refuse_before_payload_change() {
    let (mut backing,token)=backing();let store=backing.store.as_mut().unwrap();
    unsafe {(*store.roots.as_ptr().add(token.ordinal() as usize)).s2_generation=u32::MAX;}
    let last=super::super::P0S2Token::new(token.ordinal(),u32::MAX);
    assert_eq!(store.checked_source_write(last,0).err().unwrap(),P0S2Failure::Store(P0S1Failure::RequestOverflow));
    unsafe {(*store.roots.as_ptr().add(token.ordinal() as usize)).s2_generation=token.generation();}
    assert_eq!(store.s2_read(token,false,0).unwrap(),0);
    unsafe {(*store.roots.as_ptr().add(token.ordinal() as usize)).s2_read_only=true;}
    assert_eq!(store.checked_source_write(token,0).err().unwrap(),P0S2Failure::WrongMode);
    unsafe {(*store.roots.as_ptr().add(token.ordinal() as usize)).s2_read_only=false;}
    assert_eq!(store.s2_read(token,false,0).unwrap(),0);
    backing.source_release(token).unwrap();assert_eq!(backing.finish().live_roots,0);
}
