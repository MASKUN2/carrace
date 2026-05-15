mod race;
mod car;

use race::Race;

fn main() {
    // Race::new()를 호출하여 구조체 인스턴스를 생성합니다.
    let mut new_race = Race::new(); // 컴파일러가 Race 타입임을 알기 때문에 생략 가능합니다.
    new_race.ready();
    new_race.start(3);
}
