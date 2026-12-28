use super::*;

#[test]
fn dispatch_guard_denies_before_handler_and_allows_others() {
    set_dispatch_guard(Arc::new(|method| {
        if method == "omnilet.camera.open" {
            Err("CAPABILITY_DENIED: test host deny".into())
        } else {
            Ok(())
        }
    }));
    assert!(check_dispatch("omnilet.camera.open").is_err());
    assert!(check_dispatch("omnilet.storage.set").is_ok());
}
