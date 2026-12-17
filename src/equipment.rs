use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Equipment {
    pub address: IpAddr,
    pub bands: Vec<u16>,
}
pub trait EquipmentAdapter {
    fn connect(&self, address: IpAddr) -> Result<Equipment, &'static str>;
}
pub struct MockAdapter { pub available: bool }
impl EquipmentAdapter for MockAdapter {
    fn connect(&self, address: IpAddr) -> Result<Equipment, &'static str> {
        if !self.available { return Err("simulated equipment unavailable"); }
        Ok(Equipment { address, bands: vec![3, 7, 8] })
    }
}
#[derive(Default)]
pub struct Inventory { equipment: Option<Equipment> }
impl Inventory {
    pub fn connect(&mut self, adapter: &dyn EquipmentAdapter, address: IpAddr) -> Result<(), &'static str> {
        self.equipment = None;
        self.equipment = Some(adapter.connect(address)?);
        Ok(())
    }
    pub fn require_equipment(&self) -> Result<&Equipment, &'static str> {
        self.equipment.as_ref().ok_or("configure and connect equipment first")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equipment_gate() {
        let mut inventory = Inventory::default();
        assert!(inventory.require_equipment().is_err());
        let ip = "192.0.2.10".parse().unwrap();
        assert!(inventory.connect(&MockAdapter { available: false }, ip).is_err());
        inventory.connect(&MockAdapter { available: true }, ip).unwrap();
        assert_eq!(inventory.require_equipment().unwrap().bands, vec![3,7,8]);
    }
}
