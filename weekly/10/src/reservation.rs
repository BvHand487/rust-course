use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::ops::AddAssign;

#[derive(Clone)]
pub struct Customer {
    name: String,
    email: String,
    id: u64,
}

impl fmt::Display for Customer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.email)
    }
}

impl PartialEq for Customer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Customer {
    pub fn new(name: impl Into<String>, email: impl Into<String>, id: u64) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            id: id,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum RoomType {
    Single,
    Double,
    Apartment,
}

#[derive(Clone, Copy)]
pub struct Room {
    number: u64,
    room_type: RoomType,
    price: f32,
}

impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?} at ${}", self.number, self.room_type, self.price)
    }
}

impl Room {
    pub fn new(number: u64, room_type: RoomType, price: f32) -> Self {
        Self {
            number,
            room_type,
            price,
        }
    }
}

impl PartialEq for Room {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number && self.room_type == other.room_type
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ReservationStatus {
    Pending,
    Confirmed,
    Cancelled,
    Completed,
}

#[derive(PartialEq, Clone)]
pub struct Reservation {
    customer: Customer,
    room: Room,
    nights: u64,
    status: ReservationStatus,
}

impl fmt::Display for Reservation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {:?} reservation for {} for {} nights.",
            self.customer, self.status, self.room, self.nights
        )
    }
}

impl Reservation {
    pub fn new(customer: Customer, room: Room, nights: u64, status: ReservationStatus) -> Self {
        Self {
            customer,
            room,
            nights,
            status,
        }
    }
}

pub trait PriceCalculator {
    fn calculate_price(&self) -> f32;
}

impl PriceCalculator for Reservation {
    fn calculate_price(&self) -> f32 {
        if self.status == ReservationStatus::Cancelled {
            return 0.0;
        }

        let base_price = self.room.price * (self.nights as f32);

        // for example
        let multiplier: f32 = match self.room.room_type {
            RoomType::Single => 1.0,
            RoomType::Double => 1.5,
            RoomType::Apartment => 2.0,
        };

        multiplier * base_price
    }
}

// ?
pub struct ReservationManager<K> {
    reservations: HashMap<K, Reservation>,
    next_key: K,
}

#[derive(Debug)]
pub enum ReservationError {
    InvalidInfo,
    UnknownReservation,
    AlreadyReserved,
}

impl<K> ReservationManager<K>
where
    K: Eq + Hash,                       // for hashmap
    K: Default + AddAssign<u64> + Copy, // for new keys
{
    pub fn new() -> Self {
        Self {
            reservations: HashMap::new(),
            next_key: K::default(),
        }
    }

    pub fn add(
        &mut self,
        customer: Customer,
        room: Room,
        nights: u64,
    ) -> Result<K, ReservationError> {
        if nights == 0 {
            return Err(ReservationError::InvalidInfo);
        }

        let active_room_reservation = self.reservations.values().find(|r| {
            r.room == room
                && r.status != ReservationStatus::Cancelled
                && r.status != ReservationStatus::Completed
        });

        if active_room_reservation.is_some() {
            return Err(ReservationError::AlreadyReserved);
        }

        let reservation = Reservation::new(customer, room, nights, ReservationStatus::Pending);
        let key = self.next_key;

        self.reservations.insert(key, reservation);
        self.next_key += 1;

        Ok(key)
    }

    pub fn find(&self, key: &K) -> Option<&Reservation> {
        self.reservations.get(key)
    }

    pub fn find_by_customer(&self, customer: &Customer) -> Vec<&Reservation> {
        self.reservations
            .values()
            .filter(|&r| r.customer == *customer)
            .collect()
    }

    pub fn change_status(
        &mut self,
        key: &K,
        status: ReservationStatus,
    ) -> Result<(), ReservationError> {
        let reservation = self
            .reservations
            .get_mut(key)
            .ok_or(ReservationError::UnknownReservation)?;

        match (reservation.status, status) {
            (
                ReservationStatus::Pending,
                ReservationStatus::Confirmed | ReservationStatus::Cancelled,
            ) => {
                reservation.status = status;
                Ok(())
            }
            (ReservationStatus::Confirmed, ReservationStatus::Completed) => {
                reservation.status = status;
                Ok(())
            }
            _ => Err(ReservationError::InvalidInfo),
        }
    }

    // print reservations of specific status
    pub fn print(&self, status: ReservationStatus) {
        for (_, reservation) in &self.reservations {
            if reservation.status == status {
                println!("{reservation}")
            }
        }
    }

    // print all reservations
    pub fn print_all(&self) {
        for (_, reservation) in &self.reservations {
            println!("{reservation}")
        }
    }
}
