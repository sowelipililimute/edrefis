use bevy::{prelude::*, ui::UiSystems};

#[derive(Component)]
pub struct ImageCover;

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, crop_to_cover.after(UiSystems::Layout));
}

pub fn crop_to_cover(
    images: Res<Assets<Image>>,
    mut nodes: Query<(&ComputedNode, &mut ImageNode), With<ImageCover>>,
) {
    for (computed, mut node) in &mut nodes {
        let Some(image) = images.get(&node.image) else {
            continue;
        };
        let source = image.size_f32();
        let target = computed.padding_box().size();
        if target.cmple(Vec2::ZERO).any() {
            continue;
        }

        let crop = target * (source / target).min_element();
        let rect = Some(Rect::from_center_size(source / 2., crop));
        if node.rect != rect {
            node.rect = rect;
        }
    }
}
