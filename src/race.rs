use crate::car::Car;
use std::io;

pub struct Race {
    cars : Vec<Car>,
    finish : bool
}

impl Race {
    // 생성자 역할을 하는 연관 함수 (일반적으로 new를 사용)
    pub fn new() -> Self {
        Race { // return 키워드를 생략하고 마지막에 세미콜론을 없애서 암묵적으로 반환합니다.
            cars: Vec::new(),
            finish: false
        }
    }

    pub fn ready(&mut self){
        println!("경주할 자동차 이름을 입력하세요.(이름은 쉼표(,) 기준으로 구분)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("입력을 읽지 못했습니다.");

        let names = input.trim().split(',');

        for name in names {
            let car_name = name.trim();
            if !car_name.is_empty() {
                self.add_car(Car::new(car_name.to_string()));
            }
        }
    }
    // 인스턴스 메서드 (self를 첫 번째 매개변수로 받음)
    pub fn start(&mut self, times : u8) {
        println!("자동차 경주를 시작합니다!");

        for i in 0..times {
            println!("{}번째 시도 중...", i + 1);
            self.drive_all_cars();
        }

        let max_position = self.cars.iter()
            .map(|car| car.distance)
            .max()
            .unwrap_or(0);

        let winners: Vec<String> = self.cars.iter()
            .filter(|car| car.distance == max_position)
            .map(|car| car.name.to_string())
            .collect();

        println!("최종 우승자 : {}", winners.join(", "));
        
        // 경주가 끝났으므로 finish 상태를 변경해주면 논리적으로 더 완벽합니다.
        self.finish = true;
    }

    fn drive_all_cars(&mut self) {
        for c in &mut self.cars {
            c.drive()
        }
    }

    fn add_car(&mut self, car: Car){
        if self.finish {
            panic!("Cannot add a car to a finished race");
        }
        self.cars.push(car);
    }
}