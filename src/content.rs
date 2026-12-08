//! Static course content: one Python course, 3 units, 15 lessons and
//! 45 multiple-choice challenges (Thai questions, each with a code sample and
//! three or four options).

pub struct Course {
    pub id: u32,
    pub title: &'static str,
    pub image: &'static str,
}

pub struct Unit {
    pub id: u32,
    pub course_id: u32,
    pub title: &'static str,
    pub description: &'static str,
}

pub struct Lesson {
    pub id: u32,
    pub unit_id: u32,
    pub title: &'static str,
}

pub struct Challenge {
    pub id: u32,
    pub lesson_id: u32,
    pub question: &'static str,
    /// Optional code snippet shown above the answers.
    pub code: Option<&'static str>,
}

pub struct Answer {
    pub id: u32,
    pub challenge_id: u32,
    pub text: &'static str,
    pub correct: bool,
}

/// Learners that make the leaderboard feel alive next to the guest account.
pub const RIVALS: &[(&str, u32)] = &[
    ("Nina", 240),
    ("Somchai", 180),
    ("Ploy", 120),
    ("Marco", 70),
];

pub const COURSES: &[Course] = &[Course {
    id: 1,
    title: "Python",
    image: "/assets/learn.svg",
}];

pub const UNITS: &[Unit] = &[
    Unit {
        id: 1,
        course_id: 1,
        title: "บทที่ 1",
        description: "การแสดงผล ตัวแปร และชนิดข้อมูล",
    },
    Unit {
        id: 2,
        course_id: 1,
        title: "บทที่ 2",
        description: "ตัวดำเนินการ เงื่อนไข และลูป",
    },
    Unit {
        id: 3,
        course_id: 1,
        title: "บทที่ 3",
        description: "สตริง ลิสต์ ฟังก์ชัน และโครงสร้างข้อมูล",
    },
];

pub const LESSONS: &[Lesson] = &[
    Lesson { id: 1, unit_id: 1, title: "ข้อ 1: print()" },
    Lesson { id: 2, unit_id: 1, title: "ข้อ 2: ตัวแปร" },
    Lesson { id: 3, unit_id: 1, title: "ข้อ 3: ชนิดข้อมูล" },
    Lesson { id: 4, unit_id: 1, title: "ข้อ 4: Comment" },
    Lesson { id: 5, unit_id: 1, title: "ข้อ 5: แปลงชนิดข้อมูล" },
    Lesson { id: 6, unit_id: 2, title: "ข้อ 6: Modulus" },
    Lesson { id: 7, unit_id: 2, title: "ข้อ 7: if / else" },
    Lesson { id: 8, unit_id: 2, title: "ข้อ 8: elif" },
    Lesson { id: 9, unit_id: 2, title: "ข้อ 9: for loop" },
    Lesson { id: 10, unit_id: 2, title: "ข้อ 10: continue" },
    Lesson { id: 11, unit_id: 3, title: "ข้อ 11: upper()" },
    Lesson { id: 12, unit_id: 3, title: "ข้อ 12: List" },
    Lesson { id: 13, unit_id: 3, title: "ข้อ 13: List index" },
    Lesson { id: 14, unit_id: 3, title: "ข้อ 14: def" },
    Lesson { id: 15, unit_id: 3, title: "ข้อ 15: Function return" },
];

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        id: 1,
        lesson_id: 1,
        question: "ฟังก์ชันใดใช้สำหรับแสดงผลข้อความออกทางหน้าจอใน Python?",
        code: None,
    },
    Challenge {
        id: 16,
        lesson_id: 1,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(\"Hi\", \"there\")"),
    },
    Challenge {
        id: 17,
        lesson_id: 1,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("score = 10 + 5\nprint(\"คะแนน:\", score)"),
    },
    Challenge {
        id: 2,
        lesson_id: 2,
        question: "การสร้างตัวแปรและกำหนดค่าใน Python ข้อใดถูกต้องตามหลักไวยากรณ์?",
        code: None,
    },
    Challenge {
        id: 18,
        lesson_id: 2,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("x = 5\nx = \"5\"\nprint(type(x))"),
    },
    Challenge {
        id: 19,
        lesson_id: 2,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("name = \"Ann\"\nprint(f\"Hi {name}!\")"),
    },
    Challenge {
        id: 3,
        lesson_id: 3,
        question: "ผลลัพธ์ของโค้ด x = \"Python\"; y = 3; print(type(x)) คืออะไร?",
        code: None,
    },
    Challenge {
        id: 20,
        lesson_id: 3,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(type(10 / 2))"),
    },
    Challenge {
        id: 21,
        lesson_id: 3,
        question: "โค้ดสองบรรทัดนี้แสดงผลอะไรตามลำดับ?",
        code: Some("print(7 // 2)\nprint(7 % 2)"),
    },
    Challenge {
        id: 4,
        lesson_id: 4,
        question: "ข้อใดคือวิธีเขียน Comment แบบบรรทัดเดียวที่ถูกต้องใน Python?",
        code: None,
    },
    Challenge {
        id: 22,
        lesson_id: 4,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(\"A\")  # print(\"B\")"),
    },
    Challenge {
        id: 23,
        lesson_id: 4,
        question: "ข้อใดกล่าวถูกต้องเกี่ยวกับ Comment หลายบรรทัดใน Python?",
        code: None,
    },
    Challenge {
        id: 5,
        lesson_id: 5,
        question: "การแปลงชนิดข้อมูลจากสตริง \"25\" ให้เป็นจำนวนเต็มต้องใช้ฟังก์ชันใด?",
        code: None,
    },
    Challenge {
        id: 24,
        lesson_id: 5,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(\"5\" + \"3\")"),
    },
    Challenge {
        id: 25,
        lesson_id: 5,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(int(3.9))"),
    },
    Challenge {
        id: 6,
        lesson_id: 6,
        question: "ตัวดำเนินการใดใช้สำหรับหาเศษจากการหารใน Python?",
        code: None,
    },
    Challenge {
        id: 26,
        lesson_id: 6,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("print(10 % 3)"),
    },
    Challenge {
        id: 27,
        lesson_id: 6,
        question: "เงื่อนไขใดใช้ตรวจสอบว่าตัวแปร n เป็นเลขคู่?",
        code: None,
    },
    Challenge {
        id: 7,
        lesson_id: 7,
        question: "เมื่อ a = 10 และ b = 20 โค้ด if b > a: print(\"b is greater than a\") จะแสดงผลอะไร?",
        code: None,
    },
    Challenge {
        id: 28,
        lesson_id: 7,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("score = 75\nif score >= 80:\n    grade = \"A\"\nelif score >= 70:\n    grade = \"B\"\nelse:\n    grade = \"F\"\nprint(grade)"),
    },
    Challenge {
        id: 29,
        lesson_id: 7,
        question: "ค่าโดยสารรถประจำทางข้อนี้คือเท่าไร?",
        code: Some("dist = 7\nif dist <= 5:\n    fare = 10\nelse:\n    fare = 10 + (dist - 5) * 2\nprint(fare)"),
    },
    Challenge {
        id: 8,
        lesson_id: 8,
        question: "คำสั่งใดใช้สำหรับตรวจสอบเงื่อนไขเพิ่มเติมถัดจาก if ใน Python?",
        code: None,
    },
    Challenge {
        id: 30,
        lesson_id: 8,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("score = 120\nif score < 0 or score > 100:\n    print(\"คะแนนไม่ถูกต้อง\")\nelif score >= 80:\n    print(\"A\")"),
    },
    Challenge {
        id: 31,
        lesson_id: 8,
        question: "โค้ดเครื่องคิดเลขนี้แสดงผลอะไร?",
        code: Some("a = 10\nb = 0\nop = \"/\"\nif op == \"/\" and b == 0:\n    print(\"หารด้วย 0 ไม่ได้\")"),
    },
    Challenge {
        id: 9,
        lesson_id: 9,
        question: "ลูป for x in range(3): print(x) จะพิมพ์ตัวเลขใดออกมาบ้าง?",
        code: None,
    },
    Challenge {
        id: 32,
        lesson_id: 9,
        question: "บรรทัดสุดท้ายที่โค้ดนี้แสดงผลคืออะไร?",
        code: Some("n = 3\nfor i in range(1, 13):\n    print(f\"{n} x {i} = {n * i}\")"),
    },
    Challenge {
        id: 33,
        lesson_id: 9,
        question: "โค้ดหาผลรวมนี้แสดงผลอะไร?",
        code: Some("total = 0\nfor i in range(1, 6):\n    total += i\nprint(total)"),
    },
    Challenge {
        id: 10,
        lesson_id: 10,
        question: "ในลูป while หรือ for คำสั่งใดใช้สำหรับข้ามรอบปัจจุบันไปยังรอบถัดไปทันที?",
        code: None,
    },
    Challenge {
        id: 34,
        lesson_id: 10,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("for n in range(1, 6):\n    if n % 2:\n        continue\n    print(n)"),
    },
    Challenge {
        id: 35,
        lesson_id: 10,
        question: "โค้ดนี้นับเลขคู่ในลิสต์ได้กี่ตัว และผลรวมเท่าไร?",
        code: Some("nums = [12, 7, 9, 20, 4, 15, 8]\neven = [x for x in nums if x % 2 == 0]\nprint(len(even), sum(even))"),
    },
    Challenge {
        id: 11,
        lesson_id: 11,
        question: "ผลลัพธ์ของ txt = \"Hello World\"; print(txt.upper()) คืออะไร?",
        code: None,
    },
    Challenge {
        id: 36,
        lesson_id: 11,
        question: "โค้ดกลับด้านสตริงนี้แสดงผลอะไร?",
        code: Some("text = \"Lingo\"\nprint(text[::-1])"),
    },
    Challenge {
        id: 37,
        lesson_id: 11,
        question: "โค้ดนับสระนี้แสดงผลอะไร?",
        code: Some("text = \"Programming\"\ncount = 0\nfor ch in text.lower():\n    if ch in \"aeiou\":\n        count += 1\nprint(count)"),
    },
    Challenge {
        id: 12,
        lesson_id: 12,
        question: "โครงสร้างข้อมูลใดใน Python ใช้เครื่องหมายวงเล็บเหลี่ยม [...] และแก้ไขสมาชิกภายในได้?",
        code: None,
    },
    Challenge {
        id: 38,
        lesson_id: 12,
        question: "โค้ดหาค่ามากสุด/น้อยสุดโดยไม่ใช้ max() และ min() นี้แสดงผลอะไร?",
        code: Some("nums = [4, 9, 2, 7, 5]\nmaximum = nums[0]\nminimum = nums[0]\nfor x in nums:\n    if x > maximum:\n        maximum = x\n    if x < minimum:\n        minimum = x\nprint(maximum, minimum)"),
    },
    Challenge {
        id: 39,
        lesson_id: 12,
        question: "โค้ดกรองชื่อยาวกว่า 5 ตัวอักษรนี้แสดงผลอะไร?",
        code: Some("names = [\"Somchai\", \"Ann\", \"Nattapong\", \"Bo\", \"Kittisak\"]\nlong = [n for n in names if len(n) > 5]\nprint(long)"),
    },
    Challenge {
        id: 13,
        lesson_id: 13,
        question: "จาก fruits = [\"apple\", \"banana\", \"cherry\"] คำสั่ง print(fruits[1]) จะแสดงผลอะไร?",
        code: None,
    },
    Challenge {
        id: 40,
        lesson_id: 13,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("nums = [10, 20, 30, 40]\nprint(nums[-1])"),
    },
    Challenge {
        id: 41,
        lesson_id: 13,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("nums = [10, 20, 30, 40]\nprint(nums[1:3])"),
    },
    Challenge {
        id: 14,
        lesson_id: 14,
        question: "คำสงวนใดใช้สำหรับสร้างฟังก์ชันใน Python?",
        code: None,
    },
    Challenge {
        id: 42,
        lesson_id: 14,
        question: "โค้ดนี้แสดงผลอะไร?",
        code: Some("def greet(name):\n    print(\"Hi\", name)\n\ngreet(\"Ann\")"),
    },
    Challenge {
        id: 43,
        lesson_id: 14,
        question: "ฟังก์ชันแปลงอุณหภูมินี้พิมพ์อะไร?",
        code: Some("def convert(c):\n    f = c * 1.8 + 32\n    k = c + 273.15\n    return f, k\n\nf, k = convert(25)\nprint(f, k)"),
    },
    Challenge {
        id: 15,
        lesson_id: 15,
        question: "ผลลัพธ์ของ def add_ten(n): return n + 10; print(add_ten(5)) คืออะไร?",
        code: None,
    },
    Challenge {
        id: 44,
        lesson_id: 15,
        question: "โค้ดนี้พิมพ์อะไรตามลำดับ?",
        code: Some("def show(n):\n    print(n * 2)\n\nresult = show(4)\nprint(result)"),
    },
    Challenge {
        id: 45,
        lesson_id: 15,
        question: "ฟังก์ชันหาผลรวม 1 ถึง N นี้พิมพ์อะไร?",
        code: Some("def total(n):\n    total = 0\n    for i in range(1, n + 1):\n        total += i\n    return total\n\nprint(total(10))"),
    },
];

pub const ANSWERS: &[Answer] = &[
    // ข้อ 1: print()
    Answer { id: 1, challenge_id: 1, text: "echo(\"Hello World\")", correct: false },
    Answer { id: 2, challenge_id: 1, text: "print(\"Hello World\")", correct: true },
    Answer { id: 3, challenge_id: 1, text: "console.log(\"Hello World\")", correct: false },
    Answer { id: 46, challenge_id: 16, text: "Hithere", correct: false },
    Answer { id: 47, challenge_id: 16, text: "Hi there", correct: true },
    Answer { id: 48, challenge_id: 16, text: "Hi-there", correct: false },
    Answer { id: 49, challenge_id: 16, text: "เกิด SyntaxError", correct: false },
    Answer { id: 50, challenge_id: 17, text: "คะแนน: 15", correct: true },
    Answer { id: 51, challenge_id: 17, text: "คะแนน: 10 + 5", correct: false },
    Answer { id: 52, challenge_id: 17, text: "\"คะแนน:\" 15", correct: false },
    Answer { id: 53, challenge_id: 17, text: "เกิด TypeError เพราะ print รับได้ทีละค่า", correct: false },

    // ข้อ 2: ตัวแปร
    Answer { id: 4, challenge_id: 2, text: "int x = 5", correct: false },
    Answer { id: 5, challenge_id: 2, text: "x := 5", correct: false },
    Answer { id: 6, challenge_id: 2, text: "x = 5", correct: true },
    Answer { id: 54, challenge_id: 18, text: "<class 'int'>", correct: false },
    Answer { id: 55, challenge_id: 18, text: "<class 'str'>", correct: true },
    Answer { id: 56, challenge_id: 18, text: "<class 'float'>", correct: false },
    Answer { id: 57, challenge_id: 18, text: "เกิด Error เพราะกำหนดค่าใหม่ให้ตัวแปรเดิมไม่ได้", correct: false },
    Answer { id: 58, challenge_id: 19, text: "Hi {name}!", correct: false },
    Answer { id: 59, challenge_id: 19, text: "Hi Ann!", correct: true },
    Answer { id: 60, challenge_id: 19, text: "f Hi Ann!", correct: false },
    Answer { id: 61, challenge_id: 19, text: "เกิด SyntaxError เพราะใช้ f-string", correct: false },

    // ข้อ 3: ชนิดข้อมูล
    Answer { id: 7, challenge_id: 3, text: "<class 'str'>", correct: true },
    Answer { id: 8, challenge_id: 3, text: "<class 'int'>", correct: false },
    Answer { id: 9, challenge_id: 3, text: "<class 'text'>", correct: false },
    Answer { id: 62, challenge_id: 20, text: "<class 'int'>", correct: false },
    Answer { id: 63, challenge_id: 20, text: "<class 'float'>", correct: true },
    Answer { id: 64, challenge_id: 20, text: "<class 'str'>", correct: false },
    Answer { id: 65, challenge_id: 20, text: "เกิด ZeroDivisionError", correct: false },
    Answer { id: 66, challenge_id: 21, text: "3.5 แล้ว 1", correct: false },
    Answer { id: 67, challenge_id: 21, text: "3 แล้ว 1", correct: true },
    Answer { id: 68, challenge_id: 21, text: "3 แล้ว 0", correct: false },
    Answer { id: 69, challenge_id: 21, text: "4 แล้ว 1", correct: false },

    // ข้อ 4: Comment
    Answer { id: 10, challenge_id: 4, text: "// This is a comment", correct: false },
    Answer { id: 11, challenge_id: 4, text: "/* This is a comment */", correct: false },
    Answer { id: 12, challenge_id: 4, text: "# This is a comment", correct: true },
    Answer { id: 70, challenge_id: 22, text: "A", correct: true },
    Answer { id: 71, challenge_id: 22, text: "A B", correct: false },
    Answer { id: 72, challenge_id: 22, text: "B", correct: false },
    Answer { id: 73, challenge_id: 22, text: "ไม่แสดงผลอะไรเลย", correct: false },
    Answer { id: 74, challenge_id: 23, text: "ใช้ /* ... */ ครอบข้อความไว้", correct: false },
    Answer { id: 75, challenge_id: 23, text: "ใช้ # นำหน้าแต่ละบรรทัด หรือเขียนข้อความใน \"\"\"...\"\"\" (docstring)", correct: true },
    Answer { id: 76, challenge_id: 23, text: "ใช้ <!-- ... --> ครอบข้อความ", correct: false },
    Answer { id: 77, challenge_id: 23, text: "Python ไม่รองรับ comment เลย", correct: false },

    // ข้อ 5: แปลงชนิดข้อมูล
    Answer { id: 13, challenge_id: 5, text: "int(\"25\")", correct: true },
    Answer { id: 14, challenge_id: 5, text: "str(\"25\")", correct: false },
    Answer { id: 15, challenge_id: 5, text: "float(\"25\")", correct: false },
    Answer { id: 78, challenge_id: 24, text: "8", correct: false },
    Answer { id: 79, challenge_id: 24, text: "53", correct: true },
    Answer { id: 80, challenge_id: 24, text: "\"53\" (มีเครื่องหมายคำพูดติดมาด้วย)", correct: false },
    Answer { id: 81, challenge_id: 24, text: "เกิด TypeError", correct: false },
    Answer { id: 82, challenge_id: 25, text: "4", correct: false },
    Answer { id: 83, challenge_id: 25, text: "3", correct: true },
    Answer { id: 84, challenge_id: 25, text: "3.9", correct: false },
    Answer { id: 85, challenge_id: 25, text: "เกิด ValueError", correct: false },

    // ข้อ 6: Modulus
    Answer { id: 16, challenge_id: 6, text: "/", correct: false },
    Answer { id: 17, challenge_id: 6, text: "%", correct: true },
    Answer { id: 18, challenge_id: 6, text: "//", correct: false },
    Answer { id: 86, challenge_id: 26, text: "3", correct: false },
    Answer { id: 87, challenge_id: 26, text: "1", correct: true },
    Answer { id: 88, challenge_id: 26, text: "0", correct: false },
    Answer { id: 89, challenge_id: 26, text: "3.33", correct: false },
    Answer { id: 90, challenge_id: 27, text: "n % 2 == 0", correct: true },
    Answer { id: 91, challenge_id: 27, text: "n % 2 == 1", correct: false },
    Answer { id: 92, challenge_id: 27, text: "n / 2 == 0", correct: false },
    Answer { id: 93, challenge_id: 27, text: "n % 2 = 0", correct: false },

    // ข้อ 7: if / else
    Answer { id: 19, challenge_id: 7, text: "b is greater than a", correct: true },
    Answer { id: 20, challenge_id: 7, text: "a is greater than b", correct: false },
    Answer { id: 21, challenge_id: 7, text: "เกิด Error เพราะไม่มีวงเล็บ", correct: false },
    Answer { id: 94, challenge_id: 28, text: "A", correct: false },
    Answer { id: 95, challenge_id: 28, text: "B", correct: true },
    Answer { id: 96, challenge_id: 28, text: "F", correct: false },
    Answer { id: 97, challenge_id: 28, text: "เกิด SyntaxError", correct: false },
    Answer { id: 98, challenge_id: 29, text: "10 บาท", correct: false },
    Answer { id: 99, challenge_id: 29, text: "12 บาท", correct: false },
    Answer { id: 100, challenge_id: 29, text: "14 บาท", correct: true },
    Answer { id: 101, challenge_id: 29, text: "24 บาท", correct: false },

    // ข้อ 8: elif
    Answer { id: 22, challenge_id: 8, text: "elseif", correct: false },
    Answer { id: 23, challenge_id: 8, text: "elif", correct: true },
    Answer { id: 24, challenge_id: 8, text: "else if", correct: false },
    Answer { id: 102, challenge_id: 30, text: "A", correct: false },
    Answer { id: 103, challenge_id: 30, text: "คะแนนไม่ถูกต้อง", correct: true },
    Answer { id: 104, challenge_id: 30, text: "F", correct: false },
    Answer { id: 105, challenge_id: 30, text: "ไม่แสดงผลอะไรเลย", correct: false },
    Answer { id: 106, challenge_id: 31, text: "0", correct: false },
    Answer { id: 107, challenge_id: 31, text: "10", correct: false },
    Answer { id: 108, challenge_id: 31, text: "หารด้วย 0 ไม่ได้", correct: true },
    Answer { id: 109, challenge_id: 31, text: "เกิด ZeroDivisionError", correct: false },

    // ข้อ 9: for loop
    Answer { id: 25, challenge_id: 9, text: "0, 1, 2", correct: true },
    Answer { id: 26, challenge_id: 9, text: "1, 2, 3", correct: false },
    Answer { id: 27, challenge_id: 9, text: "0, 1, 2, 3", correct: false },
    Answer { id: 110, challenge_id: 32, text: "3 x 12 = 36", correct: true },
    Answer { id: 111, challenge_id: 32, text: "12 x 3 = 36", correct: false },
    Answer { id: 112, challenge_id: 32, text: "3 x 13 = 39", correct: false },
    Answer { id: 113, challenge_id: 32, text: "3 x 12 = 12", correct: false },
    Answer { id: 114, challenge_id: 33, text: "10", correct: false },
    Answer { id: 115, challenge_id: 33, text: "15", correct: true },
    Answer { id: 116, challenge_id: 33, text: "21", correct: false },
    Answer { id: 117, challenge_id: 33, text: "5", correct: false },

    // ข้อ 10: continue
    Answer { id: 28, challenge_id: 10, text: "break", correct: false },
    Answer { id: 29, challenge_id: 10, text: "continue", correct: true },
    Answer { id: 30, challenge_id: 10, text: "skip", correct: false },
    Answer { id: 118, challenge_id: 34, text: "1 3 5", correct: false },
    Answer { id: 119, challenge_id: 34, text: "2 4", correct: true },
    Answer { id: 120, challenge_id: 34, text: "1 2 3 4 5", correct: false },
    Answer { id: 121, challenge_id: 34, text: "4 2", correct: false },
    Answer { id: 122, challenge_id: 35, text: "3 ตัว ผลรวม 36", correct: false },
    Answer { id: 123, challenge_id: 35, text: "4 ตัว ผลรวม 44", correct: true },
    Answer { id: 124, challenge_id: 35, text: "4 ตัว ผลรวม 36", correct: false },
    Answer { id: 125, challenge_id: 35, text: "3 ตัว ผลรวม 44", correct: false },

    // ข้อ 11: upper()
    Answer { id: 31, challenge_id: 11, text: "hello world", correct: false },
    Answer { id: 32, challenge_id: 11, text: "HELLO WORLD", correct: true },
    Answer { id: 33, challenge_id: 11, text: "Hello World", correct: false },
    Answer { id: 126, challenge_id: 36, text: "ogniL", correct: true },
    Answer { id: 127, challenge_id: 36, text: "Lingo", correct: false },
    Answer { id: 128, challenge_id: 36, text: "L", correct: false },
    Answer { id: 129, challenge_id: 36, text: "Lingoo", correct: false },
    Answer { id: 130, challenge_id: 37, text: "2", correct: false },
    Answer { id: 131, challenge_id: 37, text: "3", correct: true },
    Answer { id: 132, challenge_id: 37, text: "4", correct: false },
    Answer { id: 133, challenge_id: 37, text: "5", correct: false },

    // ข้อ 12: List
    Answer { id: 34, challenge_id: 12, text: "List", correct: true },
    Answer { id: 35, challenge_id: 12, text: "Tuple", correct: false },
    Answer { id: 36, challenge_id: 12, text: "Set", correct: false },
    Answer { id: 134, challenge_id: 38, text: "9 2", correct: true },
    Answer { id: 135, challenge_id: 38, text: "2 9", correct: false },
    Answer { id: 136, challenge_id: 38, text: "9 4", correct: false },
    Answer { id: 137, challenge_id: 38, text: "เกิด Error เพราะยังไม่ได้ใช้ max() หรือ min()", correct: false },
    Answer { id: 138, challenge_id: 39, text: "['Somchai', 'Ann', 'Nattapong', 'Bo', 'Kittisak']", correct: false },
    Answer { id: 139, challenge_id: 39, text: "['Somchai', 'Nattapong', 'Kittisak']", correct: true },
    Answer { id: 140, challenge_id: 39, text: "['Ann', 'Bo']", correct: false },
    Answer { id: 141, challenge_id: 39, text: "['Somchai', 'Nattapong', 'Kittisak', 'Bo']", correct: false },

    // ข้อ 13: List index
    Answer { id: 37, challenge_id: 13, text: "apple", correct: false },
    Answer { id: 38, challenge_id: 13, text: "banana", correct: true },
    Answer { id: 39, challenge_id: 13, text: "cherry", correct: false },
    Answer { id: 142, challenge_id: 40, text: "10", correct: false },
    Answer { id: 143, challenge_id: 40, text: "40", correct: true },
    Answer { id: 144, challenge_id: 40, text: "30", correct: false },
    Answer { id: 145, challenge_id: 40, text: "เกิด IndexError", correct: false },
    Answer { id: 146, challenge_id: 41, text: "[10, 20]", correct: false },
    Answer { id: 147, challenge_id: 41, text: "[20, 30]", correct: true },
    Answer { id: 148, challenge_id: 41, text: "[20, 30, 40]", correct: false },
    Answer { id: 149, challenge_id: 41, text: "20 30", correct: false },

    // ข้อ 14: def
    Answer { id: 40, challenge_id: 14, text: "function my_func():", correct: false },
    Answer { id: 41, challenge_id: 14, text: "def my_func():", correct: true },
    Answer { id: 42, challenge_id: 14, text: "create my_func():", correct: false },
    Answer { id: 150, challenge_id: 42, text: "Hi name", correct: false },
    Answer { id: 151, challenge_id: 42, text: "Hi Ann", correct: true },
    Answer { id: 152, challenge_id: 42, text: "Hi \"Ann\"", correct: false },
    Answer { id: 153, challenge_id: 42, text: "ไม่แสดงผลอะไร เพราะไม่ได้ print ในฟังก์ชัน", correct: false },
    Answer { id: 154, challenge_id: 43, text: "77.0 298.15", correct: true },
    Answer { id: 155, challenge_id: 43, text: "25 25", correct: false },
    Answer { id: 156, challenge_id: 43, text: "77 298", correct: false },
    Answer { id: 157, challenge_id: 43, text: "(77.0, 298.15)", correct: false },

    // ข้อ 15: Function return
    Answer { id: 43, challenge_id: 15, text: "5", correct: false },
    Answer { id: 44, challenge_id: 15, text: "10", correct: false },
    Answer { id: 45, challenge_id: 15, text: "15", correct: true },
    Answer { id: 158, challenge_id: 44, text: "8 8", correct: false },
    Answer { id: 159, challenge_id: 44, text: "8 แล้ว None", correct: true },
    Answer { id: 160, challenge_id: 44, text: "None", correct: false },
    Answer { id: 161, challenge_id: 44, text: "เกิด TypeError", correct: false },
    Answer { id: 162, challenge_id: 45, text: "45", correct: false },
    Answer { id: 163, challenge_id: 45, text: "55", correct: true },
    Answer { id: 164, challenge_id: 45, text: "100", correct: false },
    Answer { id: 165, challenge_id: 45, text: "None", correct: false },
];

pub fn course(id: u32) -> Option<&'static Course> {
    COURSES.iter().find(|c| c.id == id)
}

pub fn unit(id: u32) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.id == id)
}

pub fn lesson(id: u32) -> Option<&'static Lesson> {
    LESSONS.iter().find(|l| l.id == id)
}

pub fn units_for_course(course_id: u32) -> Vec<&'static Unit> {
    UNITS.iter().filter(|u| u.course_id == course_id).collect()
}

pub fn lessons_for_unit(unit_id: u32) -> Vec<&'static Lesson> {
    LESSONS.iter().filter(|l| l.unit_id == unit_id).collect()
}

pub fn challenges_for_lesson(lesson_id: u32) -> Vec<&'static Challenge> {
    CHALLENGES
        .iter()
        .filter(|c| c.lesson_id == lesson_id)
        .collect()
}

/// Questions in a "test out" attempt. The lesson's own questions come first,
/// then review questions from the same unit, up to this many so the 80% rule
/// stays meaningful (with three questions it could only be all-or-nothing).
pub const SKIP_TEST_SIZE: usize = 5;

/// Correct answers needed to pass a test-out attempt: 80%, rounded up.
pub fn skip_pass_mark(total: usize) -> usize {
    (80 * total + 99) / 100
}

pub fn skip_test_challenges(lesson_id: u32) -> Vec<&'static Challenge> {
    let mut chosen = challenges_for_lesson(lesson_id);
    if let Some(target) = lesson(lesson_id) {
        let review = lessons_for_unit(target.unit_id)
            .into_iter()
            .filter(|other| other.id != lesson_id)
            .flat_map(|other| challenges_for_lesson(other.id));
        chosen.extend(review.take(SKIP_TEST_SIZE.saturating_sub(chosen.len())));
    }
    chosen
}

pub fn challenge(id: u32) -> Option<&'static Challenge> {
    CHALLENGES.iter().find(|c| c.id == id)
}

pub fn answers_for(challenge_id: u32) -> Vec<&'static Answer> {
    ANSWERS
        .iter()
        .filter(|a| a.challenge_id == challenge_id)
        .collect()
}

pub fn answer_for(challenge_id: u32, answer_id: u32) -> Option<&'static Answer> {
    ANSWERS
        .iter()
        .find(|a| a.challenge_id == challenge_id && a.id == answer_id)
}
