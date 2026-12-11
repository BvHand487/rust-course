#[derive(Debug)]
struct SensorData {
    temperature: f64,
    radiation_level: u32,
}

#[derive(Debug)]
struct Probe {
    name: String,
    battery_percentage: u8,
    last_reading: SensorData,
    status: String
}

fn create_sensor_data(temperature: f64, radiation_level: u32) -> SensorData
{
    SensorData { temperature, radiation_level }
}

fn create_probe(name: &str, battery_percentage: u8, sensor_data: SensorData) -> Probe
{
    Probe {
        name: name.to_string(),
        battery_percentage: battery_percentage,
        last_reading: sensor_data,
        status: "Active".to_string(),
    }
}

fn diagnostic_check(probe: &Probe)
{
    if probe.battery_percentage < 20 {
        println!("Low battery warning!");
    }
    else {
        println!("{probe:?}");
    }
}

fn recharge_probe(probe: &mut Probe, amount: u8)
{
    let new_battery = probe.battery_percentage + amount;

    probe.battery_percentage = if new_battery > 100 { 100 } else { new_battery }
}

fn update_status(probe: &mut Probe, new_status: &str)
{
    probe.status = new_status.to_string();
}

fn analyze_critical_sensor(sensor: SensorData)
{
    if sensor.radiation_level > 100 || sensor.temperature > 50.0
    {
        println!("Critical sensor!");
    }
}

fn main()
{
    let data1 = create_sensor_data(20.0, 80);

    let mut probe1 = create_probe("Probe1", 20, data1);

    diagnostic_check(&probe1);
    
    recharge_probe(&mut probe1, 100);
    update_status(&mut probe1, "Exploring");
    
    let reading = probe1.last_reading;
    analyze_critical_sensor(reading);

    /*
        Тук вече не може да се използва probe1 като цял обект (други полета могат обаче),
        понеже ownership-а над probe1.last_reading се премества в reading, а след това в
        функцията analyze_critical_sensor, където обекта се унищожава (излиза от scope-а).
    */
}
