use crate::Filter;
use crabe_framework::data::fusion::FusionSnapshot;
use crabe_framework::data::geometry::{Field, Geometry, Goal, Penalty};
use crabe_framework::data::input::vision::VisionGeometry;
use crabe_framework::data::world::{Robot, World};
use crabe_math::shape::{Circle, Line};
use log::info;
use nalgebra::Point2;

fn geometry_to_center(vision_geometry: &VisionGeometry) -> Circle {
    vision_geometry
        .field_arcs
        .get("CenterCircle")
        .map(|circle| Circle {
            center: circle.arc.center,
            radius: circle.arc.radius,
        })
        .unwrap_or_else(|| Circle {
            center: Default::default(),
            radius: vision_geometry.center_circle_radius.unwrap_or(0.5),
        })
}

fn geometry_to_penalty(vision_geometry: &VisionGeometry, positive: bool) -> Penalty {
    let factor = if positive { 1.0 } else { -1.0 };
    vision_geometry
        .field_lines
        .get("LeftFieldLeftPenaltyStretch")
        .map(|line| {
            let width = 2.0 * line.line.start.y.abs();
            let depth = (line.line.start.x - line.line.end.x).abs();
            Penalty {
                width,
                depth,
                front_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        -factor * (width / 2.0),
                    ),
                ),
                back_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        -factor * (width / 2.0),
                    ),
                ),
                left_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        factor * (width / 2.0),
                    ),
                ),
                right_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        -factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        -factor * (width / 2.0),
                    ),
                ),
            }
        })
        .unwrap_or_else(|| {
            let width = vision_geometry.penalty_area_width.unwrap_or(2.0);
            let depth = vision_geometry.penalty_area_depth.unwrap_or(1.0);
            Penalty {
                width,
                depth,
                front_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        -factor * (width / 2.0),
                    ),
                ),
                back_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        -factor * (width / 2.0),
                    ),
                ),
                left_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        factor * (width / 2.0),
                    ),
                ),
                right_line: Line::new(
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0),
                        -factor * (width / 2.0),
                    ),
                    Point2::new(
                        factor * (vision_geometry.field_length / 2.0 - depth),
                        -factor * (width / 2.0),
                    ),
                ),
            }
        }) // TODO: refactor
}

fn geometry_to_goal(vision_geometry: &VisionGeometry, positive: bool) -> Goal {
    let factor = if positive { 1.0 } else { -1.0 };
    Goal {
        width: vision_geometry.goal_width,
        depth: vision_geometry.goal_depth,
        line: Line::new(
            Point2::new(
                factor * (vision_geometry.field_length / 2.0),
                factor * (vision_geometry.goal_width / 2.0),
            ),
            Point2::new(
                factor * (vision_geometry.field_length / 2.0),
                -factor * (vision_geometry.goal_width / 2.0),
            ),
        ),
    }
}

#[derive(Debug)]
pub struct GeometryFilter;

impl Filter for GeometryFilter {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot) {
        if let Some(vision_geometry) = &fusion.geometry {
            let geometry = Geometry {
                boundary_width: vision_geometry.boundary_width,
                field: Field {
                    width: vision_geometry.field_width,
                    length: vision_geometry.field_length,
                },
                ally_goal: geometry_to_goal(vision_geometry, false),
                enemy_goal: geometry_to_goal(vision_geometry, true),
                ally_penalty: geometry_to_penalty(vision_geometry, false),
                enemy_penalty: geometry_to_penalty(vision_geometry, true),
                center: geometry_to_center(vision_geometry),
                robot_radius: vision_geometry.max_robot_radius.unwrap_or(0.09),
                ball_radius: vision_geometry.ball_radius.unwrap_or(0.0215),
            };

            world.geometry = geometry;
        }
    }
}
