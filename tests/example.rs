use enum_variant_types::VariantTypes;

#[test]
fn example() {
    #[derive(Debug, VariantTypes, Hash)]
    enum Arborangers {
        Nightsong,
        Dream,
    }

    assert_eq!(Dream, Arborangers::Dream);
    assert_ne!(Dream, Arborangers::Nightsong);
}
