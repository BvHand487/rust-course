#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookingError {
    InvalidSeat,
    AlreadyReserved,
    NotReserved,
    EmptyGroup,
}

/// A cinema hall with seats indexed from 0 to total_seats - 1.
/// `true` means that the seat is reserved.
#[derive(Debug)]
pub struct Cinema {
    seats: Vec<bool>,
}

impl Cinema {
    pub fn new(total_seats: usize) -> Self {
        Self {
            seats: vec![false; total_seats],
        }
    }

    pub fn total_seats(&self) -> usize {
        self.seats.len()
    }

    pub fn available_seats(&self) -> usize {
        self.seats.iter().filter(|&&reserved| !reserved).count()
    }

    pub fn is_available(&self, seat: usize) -> Result<bool, BookingError> {
        if seat > self.seats.len() {
            return Err(BookingError::InvalidSeat);
        }

        Ok(!self.seats[seat])
    }

    pub fn reserve(&mut self, seat: usize) -> Result<(), BookingError> {
        if seat >= self.seats.len() {
            return Err(BookingError::InvalidSeat);
        }
        if self.seats[seat] {
            return Err(BookingError::AlreadyReserved);
        }

        self.seats[seat] = true;
        Ok(())
    }

    pub fn cancel(&mut self, seat: usize) -> Result<(), BookingError> {
        if seat >= self.seats.len() {
            return Err(BookingError::InvalidSeat);
        }

        if self.seats[seat] {
            self.seats[seat] = false;
        }

        Ok(())
    }

    /// Reserves `count` consecutive seats starting from `start`.
    /// The operation must be atomic: on error no seat is changed.
    pub fn reserve_group(&mut self, start: usize, count: usize) -> Result<(), BookingError> {
        if count == 0 {
            return Err(BookingError::EmptyGroup);
        }
        if start >= self.seats.len() || count > self.seats.len() - start {
            return Err(BookingError::InvalidSeat);
        }

        for seat in start..(start + count) {
            self.reserve(seat)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Add your unit tests here.
    // Do not change the implementation above.

    // помощна ф-ция, за проверка на резервациите
    fn assert_state(
        cinema: &Cinema,
        expected_available_seats: usize,
        expected_reserved_seats: &[usize],
    ) {
        assert_eq!(
            cinema.available_seats(),
            expected_available_seats,
            "Available seats should be {expected_available_seats}",
        );

        for seat_idx in 0..cinema.total_seats() {
            let expect_available = !expected_reserved_seats.contains(&seat_idx);
            assert_eq!(cinema.is_available(seat_idx), Ok(expect_available));
        }
    }

    #[test]
    fn test_cinema_empty() {
        let cinema = Cinema::new(0);

        // invalid
        assert_eq!(
            cinema.is_available(0),
            Err(BookingError::InvalidSeat),
            "Seat 0 should be invalid"
        );

        assert_eq!(cinema.total_seats(), 0, "Total seats should be 0");
        assert_state(&cinema, 0, &[]);
    }

    #[test]
    fn test_cinema_new() {
        const SIZE: usize = 5;
        let cinema = Cinema::new(SIZE);

        // invalid
        assert_eq!(
            cinema.is_available(SIZE),
            Err(BookingError::InvalidSeat),
            "Seat {SIZE} should be invalid"
        );

        assert_eq!(cinema.total_seats(), SIZE, "Total seats should be {SIZE}");
        assert_state(&cinema, SIZE, &[]);
    }

    #[test]
    fn test_cinema_reserve_single() {
        const SIZE: usize = 5;
        let mut cinema = Cinema::new(SIZE);

        assert_eq!(
            cinema.reserve(SIZE),
            Err(BookingError::InvalidSeat),
            "Seat {SIZE} should be invalid"
        );
        assert_state(&cinema, SIZE, &[]);

        assert_eq!(cinema.reserve(0), Ok(()), "Seat 0 should be ok");
        assert_state(&cinema, SIZE - 1, &[0]);

        assert_eq!(cinema.reserve(0), Err(BookingError::AlreadyReserved));
        assert_state(&cinema, SIZE - 1, &[0]);
    }

    #[test]
    fn test_cinema_reserve_group() {
        const SIZE: usize = 5;
        let mut cinema = Cinema::new(SIZE);

        // invalid groups
        assert_eq!(
            cinema.reserve_group(0, 0),
            Err(BookingError::EmptyGroup),
            "Group is empty andshould give an error"
        );
        assert_eq!(
            cinema.reserve_group(SIZE, 0),
            Err(BookingError::EmptyGroup),
            "Group is empty and should give an error"
        );
        assert_eq!(
            cinema.reserve_group(SIZE, 1),
            Err(BookingError::InvalidSeat),
            "Group starts after {SIZE} and should give an error"
        );
        assert_eq!(
            cinema.reserve_group(SIZE - 1, 2),
            Err(BookingError::InvalidSeat),
            "Group ends after {SIZE} and should give an error"
        );

        assert_state(&cinema, SIZE, &[]);

        // reserve 3 seats
        assert_eq!(cinema.reserve_group(0, 3), Ok(()));
        assert_state(&cinema, SIZE - 3, &[0, 1, 2]);

        // reserve the rest
        assert_eq!(cinema.reserve_group(3, SIZE - 3), Ok(()));
        assert_state(&cinema, 0, &[0, 1, 2, 3, 4]);
    }

    // между грешни операции състоянието трябва да остане същото
    #[test]
    fn test_cinema_atomicity() {
        const SIZE: usize = 5;
        let mut cinema = Cinema::new(SIZE);

        // reserve middle seat
        assert_eq!(cinema.reserve(2), Ok(()));
        assert_state(&cinema, SIZE - 1, &[2]);

        // overlap group over reserved seat
        assert_eq!(
            cinema.reserve_group(0, SIZE),
            Err(BookingError::AlreadyReserved)
        );
        assert_state(&cinema, SIZE - 1, &[2]);

        assert_eq!(cinema.cancel(SIZE), Err(BookingError::InvalidSeat));
        assert_state(&cinema, SIZE - 1, &[2]);

        assert_eq!(cinema.cancel(SIZE - 1), Err(BookingError::NotReserved));
        assert_state(&cinema, SIZE - 1, &[2]);
    }

    #[test]
    fn test_cinema_cancel() {
        const SIZE: usize = 5;
        let mut cinema = Cinema::new(SIZE);

        // invalid cancels
        assert_eq!(
            cinema.cancel(SIZE),
            Err(BookingError::InvalidSeat),
            "Seat is >={SIZE} is and should be a error"
        );
        assert_eq!(
            cinema.cancel(0),
            Err(BookingError::NotReserved),
            "No seats are reserved yet and should be a error"
        );
        assert_state(&cinema, SIZE, &[]);

        // reserve then cancle
        assert_eq!(cinema.reserve(0), Ok(()));
        assert_state(&cinema, SIZE - 1, &[0]);

        assert_eq!(cinema.cancel(0), Ok(()));
        assert_state(&cinema, SIZE, &[]);
    }
}
