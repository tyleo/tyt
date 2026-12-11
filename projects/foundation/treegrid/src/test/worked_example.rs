use crate::{TreeGrid, TreeGridCellFormat, TreeGridLabel, TreeGridValue};

/// The rendering spec's worked example: two palettes of text-format
/// material factors, the second nesting one component a level deeper.
pub fn worked_example() -> TreeGrid {
    let mut grid = TreeGrid::new();
    let palette = grid.retain_root(TreeGridLabel::bare("0"));
    let base = grid.retain_child(palette, TreeGridLabel::quoted("baseColorFactor"));
    grid.node_mut(base).format = Some(TreeGridCellFormat::Text);
    grid.push_value(base, TreeGridValue::srgba8([255, 0, 0, 255]));
    grid.push_value(base, TreeGridValue::srgba8([0, 255, 0, 128]));
    let metallic = grid.retain_child(palette, TreeGridLabel::quoted("metallicFactor"));
    grid.node_mut(metallic).format = Some(TreeGridCellFormat::Text);
    grid.push_value(metallic, TreeGridValue::unorm(1.0));
    grid.push_value(metallic, TreeGridValue::unorm(0.2));
    let second = grid.retain_root(TreeGridLabel::bare("1"));
    let attribute = grid.retain_child(second, TreeGridLabel::quoted("baseColorFactor"));
    let component = grid.retain_child(attribute, TreeGridLabel::bare("a"));
    grid.node_mut(component).format = Some(TreeGridCellFormat::Text);
    grid.push_value(component, TreeGridValue::unorm8(255));
    grid
}
