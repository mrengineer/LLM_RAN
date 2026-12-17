//! Simulation-only state skeleton; no radio or subscriber credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Stopped, Running }
pub struct Simulator { state: State }
impl Default for Simulator {
    fn default() -> Self { Self { state: State::Stopped } }
}
impl Simulator {
    pub fn state(&self) -> State { self.state }
    pub fn start(&mut self, validated: bool, confirmed: bool) -> Result<(), &'static str> {
        if !validated || !confirmed { return Err("validation and confirmation required"); }
        self.state = State::Running;
        Ok(())
    }
    pub fn stop(&mut self) { self.state = State::Stopped; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_confirmation() {
        let mut sim = Simulator::default();
        assert!(sim.start(true, false).is_err());
        assert_eq!(sim.state(), State::Stopped);
        assert!(sim.start(true, true).is_ok());
        assert_eq!(sim.state(), State::Running);
        sim.stop();
        assert_eq!(sim.state(), State::Stopped);
    }
}

pub mod equipment;

pub mod diagnostics;
