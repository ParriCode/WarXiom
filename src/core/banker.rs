use crate::core::constants::Resource;
use crate::core::nation::Nation;

pub const INITIAL_BANK_RESOURCE_AMOUNT: u32 = 19;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    resources: [u32; Resource::BASIC_COUNT],
}
fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }

    a
}

impl Bank {
    pub fn new(initial_amount: u32) -> Self {
        Self {
            resources: [initial_amount; Resource::BASIC_COUNT],
        }
    }

    pub fn get_resource(&self, resource: Resource) -> u32 {
        resource
            .storage_index()
            .map_or(0, |index| self.resources[index])
    }

    pub fn all_resources(&self) -> [u32; Resource::BASIC_COUNT] {
        self.resources
    }

    pub fn market_price(&self, resource: Resource) -> Option<(u32, u32)> {
        let available = self.get_resource(resource);
        if available >= 18 {
            Some((1, 3))
        } else if available >= 15 {
            Some((1, 2))
        } else if available >= 12 {
            Some((1, 1))
        } else if available >= 9 {
            Some((2, 1))
        } else if available >= 6 {
            Some((3, 1))
        } else if available >= 3 {
            Some((4, 1))
        } else {
            None
        }
    }

    pub fn can_withdraw(&self, resource: Resource, amount: u32) -> bool {
        resource
            .storage_index()
            .map_or(false, |index| self.resources[index] >= amount)
    }

    pub fn withdraw(&mut self, resource: Resource, amount: u32) -> Result<(), String> {
        let Some(index) = resource.storage_index() else {
            return Err(format!("{} no es un recurso comerciable.", resource.name()));
        };

        if self.resources[index] < amount {
            return Err(format!("El banco no tiene {} {}.", amount, resource.name()));
        }

        self.resources[index] -= amount;
        Ok(())
    }

    pub fn deposit(&mut self, resource: Resource, amount: u32) -> Result<(), String> {
        let Some(index) = resource.storage_index() else {
            return Err(format!("{} no es un recurso comerciable.", resource.name()));
        };

        self.resources[index] = self.resources[index].saturating_add(amount);
        Ok(())
    }

    pub fn transfer_to_nation(
        &mut self,
        nation: &mut Nation,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        self.withdraw(resource, amount)?;
        nation.add_resource(resource, amount);
        Ok(())
    }

    pub fn transfer_from_nation(
        &mut self,
        nation: &mut Nation,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        if resource.storage_index().is_none() {
            return Err(format!("{} no es un recurso comerciable.", resource.name()));
        }

        if !nation.sub_resource(resource, amount) {
            return Err(format!(
                "{} no tiene {} {}.",
                nation.name,
                amount,
                resource.name()
            ));
        }

        self.deposit(resource, amount)
    }

    pub fn can_exchange_with_nation(
        &self,
        nation: &Nation,
        give_resource: Resource,
        receive_resource: Resource,
        give_amount: u32,
        receive_amount: u32,
    ) -> Result<(), String> {
        if give_resource == receive_resource {
            return Err("No puedes intercambiar un recurso por el mismo.".to_owned());
        }

        if give_resource.storage_index().is_none() {
            return Err(format!(
                "{} no es un recurso comerciable.",
                give_resource.name()
            ));
        }

        if receive_resource.storage_index().is_none() {
            return Err(format!(
                "{} no es un recurso comerciable.",
                receive_resource.name()
            ));
        }

        if nation.get_resource(give_resource) < give_amount {
            return Err(format!(
                "{} no tiene {} {}.",
                nation.name,
                give_amount,
                give_resource.name()
            ));
        }

        if !self.can_withdraw(receive_resource, receive_amount) {
            return Err(format!(
                "El banco no tiene {} {}.",
                receive_amount,
                receive_resource.name()
            ));
        }

        Ok(())
    }

    pub fn exchange_with_nation(
        &mut self,
        nation: &mut Nation,
        give_resource: Resource,
        receive_resource: Resource,
        give_amount: u32,
        receive_amount: u32,
    ) -> Result<(), String> {
        self.can_exchange_with_nation(
            nation,
            give_resource,
            receive_resource,
            give_amount,
            receive_amount,
        )?;

        nation.sub_resource(give_resource, give_amount);
        self.deposit(give_resource, give_amount)?;
        self.withdraw(receive_resource, receive_amount)?;
        nation.add_resource(receive_resource, receive_amount);
        Ok(())
    }

    pub fn market_exchange_quote(
        &self,
        give_resource: Resource,
        receive_resource: Resource,
        has_port: bool,
    ) -> Result<(u32, u32), String> {
        if give_resource == receive_resource {
            return Err("No puedes intercambiar un recurso por el mismo.".to_owned());
        }

        if give_resource.storage_index().is_none() {
            return Err(format!(
                "{} no es un recurso comerciable.",
                give_resource.name()
            ));
        }

        if receive_resource.storage_index().is_none() {
            return Err(format!(
                "{} no es un recurso comerciable.",
                receive_resource.name()
            ));
        }

        if !has_port {
            return Ok((4, 1));
        }

        let non_gold_resource = if give_resource == Resource::Gold {
            receive_resource
        } else if receive_resource == Resource::Gold {
            give_resource
        } else {
            return Err("El mercado del banco intercambia recursos usando Oro.".to_owned());
        };

        let (mut gold_cost, gold_amount) = self
            .market_price(Resource::Gold)
            .ok_or_else(|| "No hay oferta suficiente de Oro.".to_owned())?;
        let (mut resource_cost, resource_amount) = self
            .market_price(non_gold_resource)
            .ok_or_else(|| format!("No hay oferta suficiente de {}.", non_gold_resource.name()))?;
        //Si los costes son divisbles entonces dividir por el máximo común divisor entero
        if gold_cost % resource_cost == 0 {
            let d = gcd(gold_cost, resource_cost);
            gold_cost = gold_cost / d;
            resource_cost = resource_cost / d;

            Ok((gold_cost, resource_cost))
        } else if resource_cost % gold_cost == 0 {
            let d = gcd(resource_cost, gold_cost);
            gold_cost = gold_cost / d;
            resource_cost = resource_cost / d;

            Ok((gold_cost, resource_cost))
        } else {
            Ok((
                gold_amount.saturating_mul(resource_cost),
                resource_amount.saturating_mul(gold_cost),
            ))
        }
    }

    pub fn exchange_with_market(
        &mut self,
        nation: &mut Nation,
        give_resource: Resource,
        receive_resource: Resource,
        has_port: bool,
    ) -> Result<(u32, u32), String> {
        let (give_amount, receive_amount) =
            self.market_exchange_quote(give_resource, receive_resource, has_port)?;

        self.exchange_with_nation(
            nation,
            give_resource,
            receive_resource,
            give_amount,
            receive_amount,
        )?;

        Ok((give_amount, receive_amount))
    }

    pub fn buy_from_market(
        &mut self,
        nation: &mut Nation,
        receive_resource: Resource,
    ) -> Result<(u32, u32), String> {
        if receive_resource == Resource::Gold {
            return Err("El mercado vende recursos a cambio de oro.".to_owned());
        }

        let (gold_cost, receive_amount) = self.market_price(receive_resource).ok_or_else(|| {
            format!(
                "El banco no tiene oferta suficiente de {}.",
                receive_resource.name()
            )
        })?;

        self.can_exchange_with_nation(
            nation,
            Resource::Gold,
            receive_resource,
            gold_cost,
            receive_amount,
        )?;

        nation.sub_resource(Resource::Gold, gold_cost);
        self.deposit(Resource::Gold, gold_cost)?;
        self.withdraw(receive_resource, receive_amount)?;
        nation.add_resource(receive_resource, receive_amount);
        Ok((gold_cost, receive_amount))
    }
}

impl Default for Bank {
    fn default() -> Self {
        Self::new(INITIAL_BANK_RESOURCE_AMOUNT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::color::WHITE;

    #[test]
    fn exchange_with_nation_moves_resources_between_nation_and_bank() {
        let mut bank = Bank::new(19);
        let mut nation = Nation::new(0, "Jugador 1".to_owned(), WHITE);
        nation.add_resource(Resource::Wood, 4);

        let result = bank.exchange_with_nation(&mut nation, Resource::Wood, Resource::Stone, 4, 1);

        assert!(result.is_ok());
        assert_eq!(nation.get_resource(Resource::Wood), 0);
        assert_eq!(nation.get_resource(Resource::Stone), 1);
        assert_eq!(bank.get_resource(Resource::Wood), 23);
        assert_eq!(bank.get_resource(Resource::Stone), 18);
    }

    #[test]
    fn exchange_with_nation_rejects_same_resource() {
        let mut bank = Bank::new(19);
        let mut nation = Nation::new(0, "Jugador 1".to_owned(), WHITE);
        nation.add_resource(Resource::Wood, 4);

        let result = bank.exchange_with_nation(&mut nation, Resource::Wood, Resource::Wood, 4, 1);

        assert!(result.is_err());
        assert_eq!(nation.get_resource(Resource::Wood), 4);
        assert_eq!(bank.get_resource(Resource::Wood), 19);
    }

    #[test]
    fn market_exchange_without_port_uses_fixed_four_to_one() {
        let bank = Bank::new(19);

        let result = bank.market_exchange_quote(Resource::Wood, Resource::Gold, false);

        assert_eq!(result, Ok((4, 1)));
    }

    #[test]
    fn market_exchange_with_port_crosses_gold_and_resource_prices() {
        let mut bank = Bank::new(19);
        bank.withdraw(Resource::Gold, 3).unwrap();

        let buy_food = bank.market_exchange_quote(Resource::Gold, Resource::Food, true);
        let sell_food = bank.market_exchange_quote(Resource::Food, Resource::Gold, true);

        assert_eq!(bank.market_price(Resource::Gold), Some((1, 2)));
        assert_eq!(bank.market_price(Resource::Food), Some((1, 3)));
        assert_eq!(buy_food, Ok((2, 3)));
        assert_eq!(sell_food, Ok((2, 3)));
    }
}
