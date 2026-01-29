use crate::config::Config;
use crate::runtime::CrabeRuntime;
use crate::task::TaskQueue;

pub mod endpoints;

pub enum SetupError {
    IO(std::io::Error),
}

impl From<std::io::Error> for SetupError {
    fn from(err: std::io::Error) -> Self {
        SetupError::IO(err)
    }
}

fn setup_runtime(config: &Config) -> Result<CrabeRuntime, SetupError> {
    let mut tasks = TaskQueue::new();
    let (input_collector, input_emitters) = crabe_input::make_system();
    let (output_dispatcher, output_receivers) = crabe_output::make_system();
    endpoints::setup(&config.endpoints, &input_emitters, &output_receivers, &mut tasks)?;
    unimplemented!();
    /*Ok(CrabeRuntime {
        tasks,
        input_collector,
    })*/
}
