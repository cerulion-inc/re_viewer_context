// CERULION FORK (CER-2270): pins the blueprint disk-persistence switch. Its own test binary,
// because the switch is process-global.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use re_entity_db::EntityDb;
use re_log_types::{ApplicationId, StoreId, StoreKind};
use re_viewer_context::store_hub::BlueprintPersistence;
use re_viewer_context::{StoreHub, blueprint_disk_persistence, set_blueprint_disk_persistence};

#[derive(Default)]
struct DiskTouches {
    loads: AtomicUsize,
    saves: AtomicUsize,
    validations: AtomicUsize,
}

fn hub(touches: &Arc<DiskTouches>) -> StoreHub {
    let (load, save, validate) = (touches.clone(), touches.clone(), touches.clone());
    StoreHub::new(
        BlueprintPersistence {
            loader: Some(Box::new(move |_| {
                load.loads.fetch_add(1, Ordering::SeqCst);
                Ok(None)
            })),
            saver: Some(Box::new(move |_, _| {
                save.saves.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })),
            validator: Some(Box::new(move |_| {
                validate.validations.fetch_add(1, Ordering::SeqCst);
                true
            })),
            deleter: None,
        },
        &|_| {},
    )
}

fn load_activate_save(touches: &Arc<DiskTouches>) -> (usize, usize, usize) {
    let app = ApplicationId::from("go2");
    let mut hub = hub(touches);
    hub.load_persisted_blueprints_for_app(&app);
    let layout = StoreId::random(StoreKind::Blueprint, app.clone());
    hub.insert_entity_db(EntityDb::new(layout.clone()));
    hub.set_cloned_blueprint_active_for_app(&layout)
        .expect("the layout becomes active");
    hub.save_app_blueprints().expect("save runs");
    (
        touches.loads.load(Ordering::SeqCst),
        touches.saves.load(Ordering::SeqCst),
        touches.validations.load(Ordering::SeqCst),
    )
}

#[test]
fn the_switch_is_stock_until_set_then_drops_loader_and_saver_but_keeps_the_validator() {
    assert!(blueprint_disk_persistence(), "stock behaviour by default");
    assert_eq!(
        load_activate_save(&Arc::default()),
        (1, 1, 1),
        "unset: upstream behaviour"
    );

    set_blueprint_disk_persistence(false);
    assert!(!blueprint_disk_persistence());
    assert_eq!(
        load_activate_save(&Arc::default()),
        (0, 0, 1),
        "off: no disk load, no disk save, validator still runs"
    );

    set_blueprint_disk_persistence(true);
    assert_eq!(
        load_activate_save(&Arc::default()),
        (1, 1, 1),
        "back on: upstream behaviour again"
    );
}
