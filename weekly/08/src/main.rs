use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type Shared<T> = Rc<RefCell<T>>;
type VecRef<T> = Shared<Vec<T>>;
type EmployeeRef = Shared<Employee>;

struct Employee {
    name: String,
    salary: u32,
}

impl Employee {
    fn new(name: &str, salary: u32) -> Self {
        Employee {
            name: name.to_string(),
            salary: salary,
        }
    }
}
struct Department {
    employees: VecRef<EmployeeRef>,
}

struct Company {
    departments: HashMap<String, VecRef<EmployeeRef>>,
    employees: HashMap<String, EmployeeRef>,
}

impl Department {
    fn list_employees(&self) -> Vec<(String, u32)> {
        let mut emp_tuples: Vec<(String, u32)> = self
            .employees
            .borrow()
            .iter()
            .map(|emp_ref| {
                let emp = emp_ref.borrow();
                (emp.name.clone(), emp.salary)
            })
            .collect();

        // sort by name
        emp_tuples.sort_by(|emp1, emp2| emp1.0.cmp(&emp2.0));

        emp_tuples
    }
}

impl Company {
    fn new() -> Self {
        Self {
            departments: HashMap::new(),
            employees: HashMap::new(),
        }
    }

    fn get_department(&self, name: &str) -> Option<Department> {
        let vec_ref = self.departments.get(name)?;

        Some(Department {
            employees: Rc::clone(vec_ref),
        })
    }

    fn add_employee(&mut self, department: &str, name: &str, salary: u32) -> bool {
        let vec_ref = self
            .departments
            .entry(department.to_string())
            .or_insert_with(|| Rc::new(RefCell::new(Vec::new())));

        let emp_ref = self
            .employees
            .entry(name.to_string())
            .or_insert_with(|| Rc::new(RefCell::new(Employee::new(name, salary))));

        // check if already in department
        for emp in vec_ref.borrow().iter() {
            if emp.borrow().name == emp_ref.borrow().name {
                return false;
            }
        }

        vec_ref.borrow_mut().push(Rc::clone(emp_ref));

        true
    }

    fn give_raise(&mut self, name: &str, amount: u32) -> bool {
        let Some(emp_ref) = self.employees.get(name) else {
            return false;
        };

        let mut emp = emp_ref.borrow_mut();

        if let Some(sum) = emp.salary.checked_add(amount) {
            emp.salary = sum;
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut company = Company::new();

    assert!(company.add_employee("Engineering", "Alice", 3000));

    assert!(company.add_employee("Sales", "Alice", 5000));

    // Alice е един и същ служител в двата отдела.
    // Запазва се първоначалната ѝ заплата.
    let sales = company.get_department("Sales").unwrap();

    assert_eq!(sales.list_employees(), vec![("Alice".to_string(), 3000)]);

    // Променяме заплатата след получаването на отдела.
    assert!(company.give_raise("Alice", 500));

    assert_eq!(sales.list_employees(), vec![("Alice".to_string(), 3500)]);

    // Добавяме още един служител.
    assert!(company.add_employee("Sales", "Bob", 2000));

    // Вече полученият отдел вижда новия служител.
    assert_eq!(
        sales.list_employees(),
        vec![("Alice".to_string(), 3500), ("Bob".to_string(), 2000),]
    );

    // Повторното добавяне не създава дубликат.
    assert!(!company.add_employee("Sales", "Alice", 4000));

    assert_eq!(sales.list_employees().len(), 2);

    // Несъществуващ отдел.
    assert!(company.get_department("Marketing").is_none());

    // Несъществуващ служител.
    assert!(!company.give_raise("Unknown", 500));

    // Отделът продължава да съществува
    // независимо от Company.
    drop(company);

    assert_eq!(
        sales.list_employees(),
        vec![("Alice".to_string(), 3500), ("Bob".to_string(), 2000),]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_employees() {
        let mut c1 = Company::new();

        c1.add_employee("HR", "Joe", 1000);
        assert!(c1.get_department("HR").is_some());

        c1.add_employee("Finance", "Jane", 1500);
        assert!(c1.get_department("Finance").is_some());

        // add twice
        c1.add_employee("HR", "Jane", 2000);

        // check employee list in each dept.
        let d1 = c1.get_department("HR").unwrap();
        assert_eq!(
            d1.list_employees(),
            vec![("Jane".to_string(), 1500), ("Joe".to_string(), 1000)]
        );

        let d1 = c1.get_department("Finance").unwrap();
        assert_eq!(d1.list_employees(), vec![("Jane".to_string(), 1500)]);
    }

    #[test]
    fn test_share_employees() {
        let mut c1 = Company::new();

        c1.add_employee("HR", "Joe", 1000);
        assert!(c1.get_department("HR").is_some());

        c1.give_raise("Joe", 1000);
        let employees = c1.get_department("HR").unwrap().list_employees();
        assert!(
            employees
                .iter()
                .find(|emp| emp.0 == "Joe" && emp.1 == 2000)
                .is_some()
        );

        c1.add_employee("Marketing", "Joe", 5000);
        let employees = c1.get_department("HR").unwrap().list_employees();
        assert!(
            employees
                .iter()
                .find(|emp| emp.0 == "Joe" && emp.1 == 2000)
                .is_some()
        );
    }

    #[test]
    fn test_add_after_dept() {
        let mut c1 = Company::new();

        c1.add_employee("HR", "Joe", 1000);

        assert!(c1.get_department("HR").is_some());
        let d1 = c1.get_department("HR").unwrap();

        // add someone else
        c1.add_employee("HR", "Jane", 1500);

        assert_eq!(
            d1.list_employees(),
            vec![("Jane".to_string(), 1500), ("Joe".to_string(), 1000)],
            "Should have updated"
        );
    }

    #[test]
    fn test_edge_cases() {
        let mut c1 = Company::new();

        // doesnt exist yet
        assert_eq!(c1.give_raise("Joe", 1000), false);

        // doesnt exist yet
        assert!(c1.get_department("HR").is_none());

        c1.add_employee("HR", "Joe", 1000);

        assert_eq!(
            c1.give_raise("Joe", 0),
            true,
            "No raise should be a valid cvall"
        );

        assert_eq!(
            c1.give_raise("Joe", u32::MAX),
            false,
            "Overflow should be invalid"
        );

        // drop company and check department
        let d1 = c1.get_department("HR").unwrap();
        drop(c1);

        assert_eq!(d1.list_employees(), vec![("Joe".to_string(), 1000)]);
    }
}
