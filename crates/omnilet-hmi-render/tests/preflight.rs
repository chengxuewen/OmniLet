use omnilet_hmi_render as _;

#[test]
fn dependency_probe_builds_taffy_tree_and_skia_raster_surface() {
    let mut tree: taffy::TaffyTree<()> = taffy::TaffyTree::new();
    let _leaf = tree.new_leaf(taffy::Style::DEFAULT).expect("taffy leaf");
    assert_eq!(tree.total_node_count(), 1);
    let surface = skia_safe::surfaces::raster_n32_premul((8, 8))
        .expect("skia raster surface");
    assert_eq!((surface.width(), surface.height()), (8, 8));
}
