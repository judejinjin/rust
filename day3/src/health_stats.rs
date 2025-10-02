
#![allow(dead_code)]
pub struct User {
    pub name: String,
    pub age: u32,
    pub height: f32,
    pub visit_count: u32,
    pub last_blood_pressure: Option<(u32, u32)>,
}

pub struct Measurements {
    pub height: f32,
    pub blood_pressure: (u32, u32),
}

pub struct HealthReport<'a> {
    pub patient_name: &'a str,
    pub visit_count: u32,
    pub height_change: f32,
    pub blood_pressure_change: Option<(i32, i32)>,
}

impl User {
    pub fn new(name: String, age: u32, height: f32) -> Self {
        Self { name, age, height, visit_count: 0, last_blood_pressure: None }
    }

    pub fn visit_doctor(&mut self, measurements: Measurements) -> HealthReport<'_> {
        let height_change = measurements.height - self.height;
        let blood_pressure_change = match self.last_blood_pressure {
            Some((last_systolic, last_diastolic)) => {
                Some((measurements.blood_pressure.0 as i32 - last_systolic as i32,
                      measurements.blood_pressure.1 as i32 - last_diastolic as i32))
            },
            None => None,
        };
        self.height = measurements.height;
        self.last_blood_pressure = Some(measurements.blood_pressure);
        self.visit_count += 1;
        HealthReport {
            patient_name: &self.name,
            visit_count: self.visit_count,
            height_change,
            blood_pressure_change,
        }
    }
}

#[test]
fn test_visit() {
    let mut bob = User::new(String::from("Bob"), 32, 155.2);
    assert_eq!(bob.visit_count, 0);
    let report =
        bob.visit_doctor(Measurements { height: 156.1, blood_pressure: (120, 80) });
    assert_eq!(report.patient_name, "Bob");
    assert_eq!(report.visit_count, 1);
    assert_eq!(report.blood_pressure_change, None);
    assert!((report.height_change - 0.9).abs() < 0.00001);

    let report =
        bob.visit_doctor(Measurements { height: 156.1, blood_pressure: (115, 76) });

    assert_eq!(report.visit_count, 2);
    assert_eq!(report.blood_pressure_change, Some((-5, -4)));
    assert_eq!(report.height_change, 0.0);
}