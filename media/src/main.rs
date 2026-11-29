
#[derive(Debug)]
struct Account {
    balance: i32
}

fn main() {
    let mut accounts: Vec<Account> = vec![
        Account { balance: 0 },
        Account { balance: 10 }
    ];
    
    // Add code here:
    let first_account = accounts.first_mut();
    match first_account {
        Some(account) => {
            account.balance = 30;
            println!("{:?}", account);
        }
        None => {
            println!("No account found");
        }
    }
}
