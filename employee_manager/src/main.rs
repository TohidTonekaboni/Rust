
const COMPANY_NAME: &str = "Tech Company";
const MAX_EMPLOYEES: u32 = 100;

fn apply_raise(salary: &mut f64, amount: f64) {
    *salary += amount;
}

fn main() {
    // 1. Immutable variables
    let employee_name = "Tohid";
    let employee_id = "1001";

    // 2. Shadowing: convert string ID into integer
    let employee_id: u32 = employee_id.parse().unwrap();

    // 3. Mutable variables
    let mut salary: f64 = 5000.0;
    let mut is_active: bool = true;

    // 4. Constants
    println!("Company: {}", COMPANY_NAME);
    println!("Maximum employees: {}", MAX_EMPLOYEES);

    // 5. Employee information
    println!("\n--- Employee Information ---");
    println!("Name: {}", employee_name);
    println!("ID: {}", employee_id);
    println!("Initial salary: {}", salary);
    println!("Active: {}", is_active);

    // 6. Modify mutable variables
    salary = 5500.0;
    is_active = false;

    // 7. Scope: temporary bonus calculation
    {
        let bonus = 500.0;
        println!("\nTemporary bonus: {}", bonus);
    }

    // bonus is no longer accessible here

    // 8. Modify salary through a mutable reference
    apply_raise(&mut salary, 1000.0);

    // 9. Final report
    println!("\n--- Updated Employee Information ---");
    println!("Name: {}", employee_name);
    println!("ID: {}", employee_id);
    println!("Final salary: {}", salary);
    println!("Active: {}", is_active);
}
