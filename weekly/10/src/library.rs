use std::{
    collections::{HashMap, hash_map::Entry},
    rc::Rc,
    time::SystemTime,
};

#[derive(Debug)]
pub struct Book {
    title: String,
    author: String,
    isbn: String,
    year: u32,
}

#[derive(Debug)]
pub struct Reader {
    name: String,
    id: u32,
}

impl PartialEq for Reader {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

pub trait LibraryItem: PartialEq {
    fn id(&self) -> &str;
    fn title(&self) -> &str;
    fn authors(&self) -> Vec<&str>;
}

impl LibraryItem for Book {
    fn id(&self) -> &str {
        &self.isbn
    }

    fn title(&self) -> &str {
        &self.title
    }

    fn authors(&self) -> Vec<&str> {
        vec![&self.author]
    }
}

impl PartialEq for Book {
    fn eq(&self, other: &Self) -> bool {
        self.isbn == other.isbn
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum LoanStatus {
    Active,
    Returned,
    Overdue,
}

#[derive(Debug)]
pub struct Loan<T: LibraryItem> {
    item: Rc<T>,
    reader: Reader,
    date: std::time::SystemTime,
    status: LoanStatus,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum LibraryError {
    LoanDoesntExist,
    LoanAlreadyExists,
    ItemDoesntExist,
    ItemAlreadyExists,
}

pub struct Library<T: LibraryItem> {
    items: HashMap<String, Rc<T>>,
    loans: Vec<Loan<T>>,
}

impl<T: LibraryItem> Library<T> {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
            loans: Vec::new(),
        }
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    pub fn find(&self, id: &str) -> Option<&T> {
        self.items.get(id).map(Rc::as_ref)
    }

    pub fn add(&mut self, item: T) -> Result<(), LibraryError> {
        match self.items.entry(item.id().to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(Rc::new(item));
                Ok(())
            }
            Entry::Occupied(_) => Err(LibraryError::ItemAlreadyExists),
        }
    }

    pub fn remove(&mut self, id: &str) -> Result<Rc<T>, LibraryError> {
        match self.items.entry(id.to_owned()) {
            Entry::Vacant(_) => Err(LibraryError::ItemDoesntExist),
            Entry::Occupied(entry) => {
                let item = entry.remove();
                Ok(item)
            }
        }
    }

    pub fn filter_loans<F>(&self, f: F) -> Vec<&Loan<T>>
    where
        F: Fn(&Loan<T>) -> bool,
    {
        self.loans.iter().filter(|loan| f(loan)).collect()
    }

    pub fn loan(&mut self, id: &str, reader: Reader) -> Result<(), LibraryError> {
        // find item
        let item = self.items.get(id).ok_or(LibraryError::ItemDoesntExist)?;

        // get loans for item
        let mut item_loans = self.loans.iter().filter(|&l| l.item.id() == id);

        // if theres a loan -> error
        if item_loans.any(|l| matches!(l.status, LoanStatus::Active | LoanStatus::Overdue)) {
            return Err(LibraryError::LoanAlreadyExists);
        }

        let loan = Loan {
            item: Rc::clone(item),
            reader: reader,
            date: SystemTime::now(),
            status: LoanStatus::Active,
        };

        self.loans.push(loan);

        Ok(())
    }

    pub fn hand_back(&mut self, id: &str, reader_id: u32) -> Result<(), LibraryError> {
        // find
        let loan = self
            .loans
            .iter_mut()
            .find(|l| {
                l.item.id() == id
                    && l.reader.id == reader_id
                    && matches!(l.status, LoanStatus::Active | LoanStatus::Overdue)
            })
            .ok_or(LibraryError::LoanDoesntExist)?;

        loan.status = LoanStatus::Returned;

        Ok(())
    }
}

pub fn get_latest_active_loan<T: LibraryItem>(loans: &[Loan<T>]) -> Option<&Loan<T>> {
    loans
        .iter()
        .filter(|l| l.status == LoanStatus::Active)
        .max_by_key(|l| l.date)
}
