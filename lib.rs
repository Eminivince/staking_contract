#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod staking_contract {
    use ink::scale::{Decode, Encode};
    use ink::{
        storage::{Mapping, StorageVec},
        H160, U256,
    };
    use scale_info::prelude::string::String;
    use scale_info::prelude::vec::Vec;
    use scale_info::TypeInfo;

    #[ink(storage)]
    pub struct StakingContract {
        pools: Mapping<u32, Pool>,
    }

    #[cfg_attr(
        feature = "std",
        derive(Debug, PartialEq, Eq, ink::storage::traits::StorageLayout)
    )]
    #[derive(Encode, Decode, Clone, TypeInfo)] // Add Clone here to fix the clone issue
    pub struct Pool {
        id: u32,
        name: String,
        total_staked: Balance,
        apy: u128,
        stakes: Vec<(H160, UserStake)>,
    }

    #[cfg_attr(
        feature = "std",
        derive(Debug, PartialEq, Eq, ink::storage::traits::StorageLayout)
    )]
    #[derive(Encode, Decode, Clone, TypeInfo)] // Add Clone here to fix the clone issue
    pub struct UserStake {
        staker: H160,
        amount: U256,
        pool_id: u32,
    }

    impl StakingContract {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                pools: Mapping::new(), // Correct initialization for the Mapping
            }
        }

        #[ink(message)]
        pub fn create_pool(&mut self, name: String, apy: u128) -> Pool {
            let new_pool = Pool {
                id: 0,
                name,
                total_staked: 0,
                apy,
                stakes: Vec::new(),
            };
            self.pools.insert(0, &new_pool); // Insert pool into the mapping
            new_pool
        }

        #[ink(message)]
        pub fn stake(&mut self, amount: U256, id: u32) -> UserStake {
            let pool = self.pools.get(id);

            match pool {
                Some(mut pool) => {
                    let staker = self.env().caller();
                    let user_stake = UserStake {
                        staker,
                        amount: amount,
                        pool_id: id,
                    };

                    pool.stakes.push((staker, user_stake.clone())); // Use clone
                    self.pools.insert(id, &pool); // Update the pool in the mapping
                    user_stake
                }
                None => {
                    panic!("Pool with id {} does not exist", id);
                }
            }
        }

        #[ink(message)]
        pub fn get_pool(&self, id: u32) -> Option<Pool> {
            self.pools.get(id)
        }

        #[ink(message)]
        pub fn get_stakes(&self, id: u32) -> Option<Vec<(H160, UserStake)>> {
            self.pools.get(id).map(|pool| pool.stakes.clone())
        }

        #[ink(message)]
        pub fn get_total_staked(&self, id: u32) -> Option<Balance> {
            self.pools.get(id).map(|pool| pool.total_staked)
        }

        #[ink(message)]
        pub fn get_apy(&self, id: u32) -> Option<u128> {
            self.pools.get(id).map(|pool| pool.apy)
        }

        #[ink(message)]
        pub fn get_pool_name(&self, id: u32) -> Option<String> {
            self.pools.get(id).map(|pool| pool.name.clone())
        }
    }
}
