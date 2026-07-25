fn main() {
    let acc1 = Account::new(String::from("me"), 1_00_000);
    acc1.show_balance();

    println!("======================");
    let mut acc2 = Account::new(String::from("also me"), 1_00_000);
    acc2.show_balance();
    acc2.deposit(500);
    acc2.show_balance();
    acc2.withdraw(10_000);
    acc2.show_balance();
    acc2.withdraw(10_00_000);
    acc2.show_balance();
}

struct Account {
    owner: String,
    balance: u32,
}

impl Account {
    fn new(owner: String, balance: u32) -> Self {
        let account = Self { owner, balance };
        println!("Account created for `{}`.", account.owner);
        account
    }

    fn deposit(&mut self, amount: u32) {
        self.balance += amount;
        println!("Deposited {amount}")
    }

    fn withdraw(&mut self, amount: u32) {
        if amount > self.balance {
            println!("Insufficient balance");
            return;
        }
        self.balance -= amount;
        println!("Withdrew {amount}")
    }

    fn show_balance(&self) {
        println!("Current balance:\n\t₹ {balance} /-", balance = self.balance);
    }
}
