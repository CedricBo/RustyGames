use bevy::math::UVec2;

pub fn get_coverage(position: UVec2, size: UVec2) -> (UVec2, UVec2)
{
    (position - (size / 2), position + (size.as_vec2() / 2.).ceil().as_uvec2())
}
