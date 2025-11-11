use fuzz_accounts::*;
use trident_fuzz::fuzzing::*;
mod fuzz_accounts;
mod types;

// use rektoff_example::entry;

use crate::types::rektoff_example::DepositInstruction;
use crate::types::rektoff_example::DepositInstructionAccounts;
use crate::types::rektoff_example::DepositInstructionData;
use crate::types::rektoff_example::InitializeInstruction;
use crate::types::rektoff_example::InitializeInstructionAccounts;
use crate::types::rektoff_example::InitializeInstructionData;
use crate::types::rektoff_example::WithdrawAndCloseInstruction;
use crate::types::rektoff_example::WithdrawAndCloseInstructionAccounts;
use crate::types::rektoff_example::WithdrawAndCloseInstructionData;
use crate::types::rektoff_example::WithdrawInstruction;
use crate::types::rektoff_example::WithdrawInstructionAccounts;
use crate::types::rektoff_example::WithdrawInstructionData;

pub const TOKEN_2022_PROGRAM_ID: Pubkey = pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

#[derive(FuzzTestMethods)]
struct FuzzTest {
    /// Trident client for interacting with the Solana program
    trident: Trident,
    /// Storage for all account addresses used in fuzz testing
    fuzz_accounts: AccountAddresses,
}

#[flow_executor]
impl FuzzTest {
    fn new() -> Self {
        let trident = Trident::default();

        // Deploy through the entrypoint
        // let program = TridentEntrypoint::new(rektoff_example::ID, None, processor!(entry));
        // trident.deploy_entrypoint(program);

        Self {
            trident,
            fuzz_accounts: AccountAddresses::default(),
        }
    }

    #[init]
    fn start(&mut self) {
        // Perform any initialization here, this method will be executed
        // at the start of each iteration

        let user = self.fuzz_accounts.user.insert(&mut self.trident, None);

        self.trident.airdrop(&user, 100 * LAMPORTS_PER_SOL);

        let treasury = self.fuzz_accounts.treasury.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[b"treasury", user.as_ref()],
                types::rektoff_example::program_id(),
            )),
        );

        let mint = self.fuzz_accounts.mint.insert(&mut self.trident, None);

        let res = self.trident.initialize_mint_2022(
            &mint,
            9,
            &user,
            None,
            &[MintExtension::TransferFeeConfig {
                transfer_fee_config_authority: Some(user),
                withdraw_withheld_authority: Some(user),
                transfer_fee_basis_points: 0,
                maximum_fee: u64::MAX,
            }],
        );

        assert!(
            res.is_success(),
            "Failed to initialize mint: {:#?}",
            res.logs()
        );

        let res = self
            .trident
            .initialize_associated_token_account_2022(&mint, &user, &[]);

        assert!(
            res.is_success(),
            "Failed to initialize associated token account: {:#?}",
            res.logs()
        );

        let treasury_token_account =
            self.trident
                .get_associated_token_address(&mint, &treasury, &TOKEN_2022_PROGRAM_ID);

        let init = InitializeInstruction::data(InitializeInstructionData::new())
            .accounts(InitializeInstructionAccounts::new(
                user,
                treasury,
                treasury_token_account,
                mint,
                TOKEN_2022_PROGRAM_ID,
            ))
            .instruction();

        let res = self.trident.process_transaction(&[init], "initialize");

        assert!(res.is_success(), "Failed to initialize: {:#?}", res.logs());
    }

    #[flow]
    fn flow1(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows

        let mint = self.fuzz_accounts.mint.get(&mut self.trident);

        let user = self.fuzz_accounts.user.get(&mut self.trident);

        let user_token_account =
            self.trident
                .get_associated_token_address(&mint, &user, &TOKEN_2022_PROGRAM_ID);

        let res = self
            .trident
            .mint_to_2022(&user_token_account, &mint, &user, 100_000_000_000);

        assert!(
            res.is_success(),
            "Failed to mint to associated token account: {:#?}",
            res.logs()
        );

        let treasury = self.fuzz_accounts.treasury.get(&mut self.trident);

        let treasury_token_account =
            self.trident
                .get_associated_token_address(&mint, &treasury, &TOKEN_2022_PROGRAM_ID);

        let amount = self.trident.random_from_range(0..100_000_000_000);

        let treasury_before = self
            .trident
            .get_token_account_2022(treasury_token_account)
            .expect("Failed to get token account");

        let deposit = DepositInstruction::data(DepositInstructionData::new(amount))
            .accounts(DepositInstructionAccounts::new(
                user,
                user_token_account,
                treasury,
                treasury_token_account,
                mint,
                TOKEN_2022_PROGRAM_ID,
            ))
            .instruction();

        let res = self.trident.process_transaction(&[deposit], "deposit");

        assert!(res.is_success(), "Failed to deposit: {:#?}", res.logs());

        let treasury_after = self
            .trident
            .get_token_account_2022(treasury_token_account)
            .expect("Failed to get token account");

        self.invariant_deposit(treasury_before, treasury_after, amount);
    }

    #[flow]
    fn flow2(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows

        let mint = self.fuzz_accounts.mint.get(&mut self.trident);

        let user = self.fuzz_accounts.user.get(&mut self.trident);

        let user_token_account =
            self.trident
                .get_associated_token_address(&mint, &user, &TOKEN_2022_PROGRAM_ID);

        let treasury = self.fuzz_accounts.treasury.get(&mut self.trident);

        let treasury_token_account =
            self.trident
                .get_associated_token_address(&mint, &treasury, &TOKEN_2022_PROGRAM_ID);

        let amount = self.trident.random_from_range(0..100_000_000_000);

        let withdraw = WithdrawInstruction::data(WithdrawInstructionData::new(amount))
            .accounts(WithdrawInstructionAccounts::new(
                user,
                user_token_account,
                treasury,
                treasury_token_account,
                mint,
                TOKEN_2022_PROGRAM_ID,
            ))
            .instruction();

        let res = self.trident.process_transaction(&[withdraw], "withdraw");

        // assert!(res.is_success(), "Failed to withdraw: {:#?}", res.logs());
    }

    #[end]
    fn end(&mut self) {
        // Perform any cleanup here, this method will be executed
        // at the end of each iteration

        let user = self.fuzz_accounts.user.get(&mut self.trident);
        let treasury = self.fuzz_accounts.treasury.get(&mut self.trident);

        let mint = self.fuzz_accounts.mint.get(&mut self.trident);

        let user_token_account =
            self.trident
                .get_associated_token_address(&mint, &user, &TOKEN_2022_PROGRAM_ID);

        let treasury_token_account =
            self.trident
                .get_associated_token_address(&mint, &treasury, &TOKEN_2022_PROGRAM_ID);

        // self.trident
        //     .mint_to_2022(&treasury_token_account, &mint, &user, 100_000_000_000);

        let withdraw_and_close =
            WithdrawAndCloseInstruction::data(WithdrawAndCloseInstructionData::new())
                .accounts(WithdrawAndCloseInstructionAccounts::new(
                    user,
                    user_token_account,
                    treasury,
                    treasury_token_account,
                    mint,
                    TOKEN_2022_PROGRAM_ID,
                ))
                .instruction();

        let res = self
            .trident
            .process_transaction(&[withdraw_and_close], "withdraw_and_close");

        assert!(
            res.is_success(),
            "Failed to withdraw and close: {:#?}",
            res.logs()
        );
    }

    fn invariant_deposit(
        &mut self,
        treasury_before: TokenAccountWithExtensions,
        treasury_after: TokenAccountWithExtensions,
        amount: u64,
    ) {
        assert!(treasury_after.account.amount - amount == treasury_before.account.amount);
    }
}

fn main() {
    FuzzTest::fuzz(10000, 10);
}
