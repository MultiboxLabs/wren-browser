use super::*;
use crate::db::{NewSpace, SpaceTheme, test_db};

fn add_space(db: &Db, profile: &str, name: &str) -> SpaceId {
    db.create_space(
        profile,
        NewSpace {
            name: name.into(),
            icon: "lucide:orbit".into(),
            theme: SpaceTheme::default_for("#ffffff"),
        },
    )
    .unwrap()
    .id
}

fn tab_row(id: PinId) -> PinRow {
    PinRow {
        id,
        name: None,
        kind: PinKind::Tab(PinPage {
            url: format!("https://example.com/{id}"),
            title: format!("Tab {id}"),
            favicon: None,
        }),
        last_active: 0,
    }
}

#[test]
fn away_is_another_page_of_any_scheme_or_fragment() {
    assert!(!is_away("http://google.com", "https://google.com/#dawfaw"));
    assert!(!is_away("https://google.com/", "https://google.com"));
    assert!(!is_away(
        "https://mail.example.com/#inbox",
        "https://mail.example.com/#inbox/12"
    ));
    assert!(!is_away(
        "http://example.com?a=1#frag",
        "https://example.com/?a=1"
    ));
    assert!(is_away("https://google.com/", "https://google.com/e"));
    assert!(is_away(
        "https://google.com/?q=a",
        "https://google.com/?q=b"
    ));
    assert!(is_away("https://google.com/", "https://www.google.com/"));
    assert!(is_away("https://example.com:8443/", "https://example.com/"));
    assert!(!is_away("chrome://settings", "chrome://settings"));
    assert!(is_away("chrome://settings", "chrome://history"));
    assert!(!is_away("", ""));
}

#[test]
fn pin_target_resolves_for_spaces_profiles_and_incognito() {
    let db = test_db();
    let space = add_space(&db, "work", "Work");

    let incognito = Place::Profile {
        id: "work".into(),
        off_the_record: true,
    };
    assert!(PinTarget::Favorites.resolve_in(&db, &incognito).is_err());
    assert!(
        PinTarget::Space { parent: None }
            .resolve_in(&db, &incognito)
            .is_err()
    );

    let profile = Place::Profile {
        id: "work".into(),
        off_the_record: false,
    };
    assert_eq!(
        PinTarget::Favorites.resolve_in(&db, &profile).unwrap(),
        PinPlace::Favorites {
            profile: "work".into()
        }
    );
    assert!(
        PinTarget::Space { parent: None }
            .resolve_in(&db, &profile)
            .is_err()
    );

    let space_place = Place::Space(space);
    assert_eq!(
        PinTarget::Favorites.resolve_in(&db, &space_place).unwrap(),
        PinPlace::Favorites {
            profile: "work".into()
        }
    );
    assert_eq!(
        PinTarget::Space { parent: Some(42) }
            .resolve_in(&db, &space_place)
            .unwrap(),
        PinPlace::Space {
            space,
            parent: Some(42)
        }
    );
    assert!(
        PinTarget::Favorites
            .resolve_in(&db, &Place::Space(999))
            .is_err()
    );
}

#[test]
fn shows_in_checks_space_and_profile_visibility() {
    let db = test_db();
    let work_space = add_space(&db, "work", "Work");
    let home_space = add_space(&db, "home", "Home");
    let incognito = Place::Profile {
        id: "work".into(),
        off_the_record: true,
    };

    // Space pins only show in their own space.
    assert!(shows_in(&db, &Place::Space(work_space), "work", Some(work_space)).unwrap());
    assert!(!shows_in(&db, &Place::Space(home_space), "work", Some(work_space)).unwrap());
    assert!(!shows_in(&db, &incognito, "work", Some(work_space)).unwrap());

    // Favourites show in any space of the profile and its profile window, never incognito.
    assert!(shows_in(&db, &Place::Space(work_space), "work", None).unwrap());
    assert!(!shows_in(&db, &Place::Space(home_space), "work", None).unwrap());
    assert!(
        shows_in(
            &db,
            &Place::Profile {
                id: "work".into(),
                off_the_record: false
            },
            "work",
            None
        )
        .unwrap()
    );
    assert!(!shows_in(&db, &incognito, "work", None).unwrap());
}

#[test]
fn layout_conversions_round_trip() {
    assert_eq!(
        split_layout(pin_layout(SplitLayout::SideBySide)),
        SplitLayout::SideBySide
    );
    assert_eq!(
        split_layout(pin_layout(SplitLayout::Stacked)),
        SplitLayout::Stacked
    );
}

#[test]
fn in_folder_finds_direct_and_nested_folders() {
    let rows = vec![
        tab_row(1),
        PinRow {
            id: 10,
            name: Some("Outer".into()),
            kind: PinKind::Folder {
                open: true,
                items: vec![
                    tab_row(2),
                    PinRow {
                        id: 20,
                        name: Some("Inner".into()),
                        kind: PinKind::Folder {
                            open: false,
                            items: vec![tab_row(3)],
                        },
                        last_active: 0,
                    },
                ],
            },
            last_active: 0,
        },
    ];
    let outer = in_folder(rows.clone(), 10).unwrap();
    assert_eq!(outer.iter().map(|r| r.id).collect::<Vec<_>>(), vec![2, 20]);
    let inner = in_folder(rows.clone(), 20).unwrap();
    assert_eq!(inner.iter().map(|r| r.id).collect::<Vec<_>>(), vec![3]);
    assert!(in_folder(rows.clone(), 1).is_none());
    assert!(in_folder(rows, 999).is_none());
}

#[test]
fn folders_in_db_lists_nested_folders_in_tree_order() {
    let db = test_db();
    let space = add_space(&db, "work", "Work");
    let top = PinPlace::Space {
        space,
        parent: None,
    };
    let outer = db
        .create_pin(
            &top,
            None,
            NewPin::Folder {
                name: "Outer".into(),
            },
        )
        .unwrap();
    let inner = db
        .create_pin(
            &PinPlace::Space {
                space,
                parent: Some(outer),
            },
            None,
            NewPin::Folder {
                name: "Inner".into(),
            },
        )
        .unwrap();
    db.create_pin(
        &top,
        None,
        NewPin::Tab(PinPage {
            url: "https://example.com".into(),
            title: "Example".into(),
            favicon: None,
        }),
    )
    .unwrap();
    let sibling = db
        .create_pin(
            &top,
            None,
            NewPin::Folder {
                name: "Sibling".into(),
            },
        )
        .unwrap();

    assert_eq!(
        folders_in_db(&db, space).unwrap(),
        vec![
            (outer, "Outer".into()),
            (inner, "Inner".into()),
            (sibling, "Sibling".into()),
        ]
    );
}

#[test]
fn merge_page_preserves_captured_title_and_favicon_for_unloaded_recreated_tabs() {
    let captured = PinPage {
        url: "https://example.com/page".into(),
        title: "Real Page Title".into(),
        favicon: Some(vec![1, 2, 3]),
    };
    let unloaded = PinPage {
        url: "https://example.com/page".into(),
        title: "example.com".into(),
        favicon: None,
    };
    let merged = merge_page(unloaded.clone(), Some(&captured));
    assert_eq!(merged.url, "https://example.com/page");
    assert_eq!(merged.title, "Real Page Title");
    assert_eq!(merged.favicon, Some(vec![1, 2, 3]));

    // Without captured fallback, the live page is kept as-is.
    assert_eq!(merge_page(unloaded.clone(), None), unloaded);

    // If the live tab already fetched a favicon, keep the live favicon.
    let loaded = PinPage {
        url: "https://example.com/page".into(),
        title: "Live".into(),
        favicon: Some(vec![9]),
    };
    assert_eq!(merge_page(loaded, Some(&captured)).favicon, Some(vec![9]));
}
