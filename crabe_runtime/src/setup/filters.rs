use crate::config::common::CommonConfig;
use crate::config::filters::FilterConfig;
use crate::setup::SetupError;
use crabe_filter::FilterChain;
use crabe_filter::filters::geometry::GeometryFilter;
use crabe_filter::filters::kinematics::KinematicsFilter;

pub fn setup(
    config: &FilterConfig,
    common_config: &CommonConfig,
) -> Result<FilterChain, SetupError> {
    let mut chain = FilterChain::new(); // TODO: builder
    chain.add_filter(KinematicsFilter);
    chain.add_filter(GeometryFilter);
    Ok(chain)
}
