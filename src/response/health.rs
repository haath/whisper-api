/// The state of the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Health
{
    Ready,
    LoadingModel,
}
