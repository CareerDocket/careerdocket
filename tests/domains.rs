use app::config::domains::{DomainError, DomainSettings, Product, normalize_host};

fn settings(base: &str) -> DomainSettings {
    DomainSettings {
        base: base.to_owned(),
        website: None,
        accounts: None,
        app: None,
        admin: None,
        agency: None,
        jobs: None,
        employers: None,
        api: None,
    }
}

#[test]
fn every_product_defaults_to_its_subdomain() {
    let domains = settings("careerdocket.org");
    let expected = [
        (Product::Website, "careerdocket.org"),
        (Product::Accounts, "accounts.careerdocket.org"),
        (Product::App, "app.careerdocket.org"),
        (Product::Admin, "admin.careerdocket.org"),
        (Product::Agency, "agency.careerdocket.org"),
        (Product::Jobs, "jobs.careerdocket.org"),
        (Product::Employers, "employers.careerdocket.org"),
        (Product::Api, "api.careerdocket.org"),
    ];

    for (product, host) in expected {
        assert_eq!(domains.host(product), host);
    }
    assert_eq!(domains.www_host(), "www.careerdocket.org");
    assert!(domains.validate().is_ok());
}

#[test]
fn overrides_and_base_domains_are_respected_and_lowercased() {
    let mut domains = settings("Example.TEST");
    domains.app = Some("Demo.CareerDocket.org".to_owned());

    assert_eq!(domains.host(Product::App), "demo.careerdocket.org");
    assert_eq!(domains.host(Product::Accounts), "accounts.example.test");
    assert_eq!(domains.host(Product::Website), "example.test");
}

#[test]
fn hosts_map_back_to_their_product() {
    let domains = settings("careerdocket.test");

    assert_eq!(domains.product_for_host("APP.careerdocket.test"), Some(Product::App));
    assert_eq!(domains.product_for_host("careerdocket.test"), Some(Product::Website));
    assert_eq!(domains.product_for_host("evil.test"), None);
    assert_eq!(domains.product_for_host("www.careerdocket.test"), None);
    assert_eq!(
        domains.product_for_request_host("admin.careerdocket.test:8000"),
        Some(Product::Admin)
    );
    assert_eq!(
        domains.product_for_request_host("accounts.careerdocket.test."),
        Some(Product::Accounts)
    );
}

#[test]
fn trusted_hosts_cover_every_product_and_www_once() {
    let hosts = settings("careerdocket.org").trusted_hosts();

    assert_eq!(hosts.len(), Product::ALL.len() + 1);
    assert!(hosts.contains(&"www.careerdocket.org".to_owned()));
    assert!(hosts.contains(&"careerdocket.org".to_owned()));
}

#[test]
fn request_hosts_are_normalized() {
    assert_eq!(
        normalize_host("App.CareerDocket.test:8000"),
        Some("app.careerdocket.test".to_owned())
    );
    assert_eq!(
        normalize_host("careerdocket.test."),
        Some("careerdocket.test".to_owned())
    );
    assert_eq!(normalize_host("evil.test/path"), None);
    assert_eq!(normalize_host(""), None);
}

#[test]
fn origins_keep_the_reference_scheme_and_port() {
    let domains = settings("careerdocket.test");

    assert_eq!(
        domains.origin(Product::Accounts, "http://app.careerdocket.test:8000"),
        "http://accounts.careerdocket.test:8000"
    );
    assert_eq!(
        domains.origin(Product::App, "https://careerdocket.test"),
        "https://app.careerdocket.test"
    );
}

#[test]
fn invalid_hosts_fail_validation() {
    for (base, reason) in [
        ("", "empty"),
        ("https://careerdocket.org", "scheme"),
        ("careerdocket.org/app", "path"),
        ("careerdocket.org:443", "port"),
        ("-careerdocket.org", "label"),
        ("career docket.org", "label"),
        ("careerdocket..org", "label"),
    ] {
        let error = settings(base).validate().expect_err(base);
        assert!(
            matches!(error, DomainError::InvalidHost { .. }),
            "{base}: expected an invalid {reason}"
        );
    }

    let mut domains = settings("careerdocket.org");
    domains.accounts = Some("https://accounts.careerdocket.org".to_owned());
    assert!(matches!(
        domains.validate(),
        Err(DomainError::InvalidHost {
            variable: "CAREERDOCKET_ACCOUNTS_HOST",
            ..
        })
    ));
}

#[test]
fn products_cannot_share_a_host() {
    let mut domains = settings("careerdocket.org");
    domains.admin = Some("APP.careerdocket.org".to_owned());

    assert!(matches!(
        domains.validate(),
        Err(DomainError::Duplicate {
            first: Product::App,
            second: Product::Admin,
            ..
        })
    ));
}

#[test]
fn products_cannot_use_the_www_host() {
    let mut domains = settings("careerdocket.org");
    domains.app = Some("www.careerdocket.org".to_owned());

    assert!(matches!(
        domains.validate(),
        Err(DomainError::ConflictsWithWww {
            product: Product::App,
            ..
        })
    ));
}

#[test]
fn only_built_products_are_implemented() {
    assert!(Product::App.is_implemented());
    assert!(!Product::Jobs.is_implemented());
    assert!(!Product::Agency.is_implemented());
}
