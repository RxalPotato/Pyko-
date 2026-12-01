<?php
declare(strict_types=1);

session_start();

const MAX_HEARTS = 5;
const REFILL_COST = 20;

function db(): PDO {
    static $pdo = null;
    if ($pdo instanceof PDO) return $pdo;
    $path = dirname(__DIR__) . '/storage/lingo.sqlite';
    $pdo = new PDO('sqlite:' . $path, null, null, [PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION]);
    $pdo->exec('PRAGMA foreign_keys = ON');
    install_database($pdo);
    return $pdo;
}

function install_database(PDO $db): void {
    $db->exec('CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE, password TEXT NOT NULL, image_src TEXT NOT NULL DEFAULT \'/assets/mascot.svg\', active_course_id INTEGER, hearts INTEGER NOT NULL DEFAULT 5, points INTEGER NOT NULL DEFAULT 0, is_pro INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)');
    $db->exec('CREATE TABLE IF NOT EXISTS courses (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, image_src TEXT NOT NULL)');
    $db->exec('CREATE TABLE IF NOT EXISTS units (id INTEGER PRIMARY KEY AUTOINCREMENT, course_id INTEGER NOT NULL REFERENCES courses(id) ON DELETE CASCADE, title TEXT NOT NULL, description TEXT NOT NULL, sort_order INTEGER NOT NULL)');
    $db->exec('CREATE TABLE IF NOT EXISTS lessons (id INTEGER PRIMARY KEY AUTOINCREMENT, unit_id INTEGER NOT NULL REFERENCES units(id) ON DELETE CASCADE, title TEXT NOT NULL, sort_order INTEGER NOT NULL)');
    $db->exec('CREATE TABLE IF NOT EXISTS challenges (id INTEGER PRIMARY KEY AUTOINCREMENT, lesson_id INTEGER NOT NULL REFERENCES lessons(id) ON DELETE CASCADE, type TEXT NOT NULL DEFAULT \'SELECT\', question TEXT NOT NULL, sort_order INTEGER NOT NULL)');
    $db->exec('CREATE TABLE IF NOT EXISTS challenge_options (id INTEGER PRIMARY KEY AUTOINCREMENT, challenge_id INTEGER NOT NULL REFERENCES challenges(id) ON DELETE CASCADE, text TEXT NOT NULL, correct INTEGER NOT NULL DEFAULT 0, image_src TEXT, audio_src TEXT)');
    $db->exec('CREATE TABLE IF NOT EXISTS challenge_progress (user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE, challenge_id INTEGER NOT NULL REFERENCES challenges(id) ON DELETE CASCADE, completed INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(user_id, challenge_id))');
    if ((int)$db->query('SELECT COUNT(*) FROM courses')->fetchColumn() === 0) seed_database($db);
}

function seed_database(PDO $db): void {
    $db->exec("INSERT INTO courses (title,image_src) VALUES ('Python','/assets/learn.svg')");
    $db->exec("INSERT INTO units (course_id,title,description,sort_order) VALUES
      (1,'บทที่ 1','การแสดงผล ตัวแปร และชนิดข้อมูล',1),
      (1,'บทที่ 2','ตัวดำเนินการ เงื่อนไข และลูป',2),
      (1,'บทที่ 3','สตริง ลิสต์ ฟังก์ชัน และโครงสร้างข้อมูล',3)");
    $db->exec("INSERT INTO lessons (unit_id,title,sort_order) VALUES
      (1,'ข้อ 1: print()',1),(1,'ข้อ 2: ตัวแปร',2),(1,'ข้อ 3: ชนิดข้อมูล',3),(1,'ข้อ 4: Comment',4),(1,'ข้อ 5: แปลงชนิดข้อมูล',5),
      (2,'ข้อ 6: Modulus',1),(2,'ข้อ 7: if / else',2),(2,'ข้อ 8: elif',3),(2,'ข้อ 9: for loop',4),(2,'ข้อ 10: continue',5),
      (3,'ข้อ 11: upper()',1),(3,'ข้อ 12: List',2),(3,'ข้อ 13: List index',3),(3,'ข้อ 14: def',4),(3,'ข้อ 15: Function return',5)");
    $db->exec("INSERT INTO challenges (lesson_id,type,question,sort_order) VALUES
      (1,'SELECT','ฟังก์ชันใดใช้สำหรับแสดงผลข้อความออกทางหน้าจอใน Python?',1),
      (2,'SELECT','การสร้างตัวแปรและกำหนดค่าใน Python ข้อใดถูกต้องตามหลักไวยากรณ์?',1),
      (3,'SELECT','ผลลัพธ์ของโค้ด x = \"Python\"; y = 3; print(type(x)) คืออะไร?',1),
      (4,'SELECT','ข้อใดคือวิธีเขียน Comment แบบบรรทัดเดียวที่ถูกต้องใน Python?',1),
      (5,'SELECT','การแปลงชนิดข้อมูลจากสตริง \"25\" ให้เป็นจำนวนเต็มต้องใช้ฟังก์ชันใด?',1),
      (6,'SELECT','ตัวดำเนินการใดใช้สำหรับหาเศษจากการหารใน Python?',1),
      (7,'SELECT','เมื่อ a = 10 และ b = 20 โค้ด if b > a: print(\"b is greater than a\") จะแสดงผลอะไร?',1),
      (8,'SELECT','คำสั่งใดใช้สำหรับตรวจสอบเงื่อนไขเพิ่มเติมถัดจาก if ใน Python?',1),
      (9,'SELECT','ลูป for x in range(3): print(x) จะพิมพ์ตัวเลขใดออกมาบ้าง?',1),
      (10,'SELECT','ในลูป while หรือ for คำสั่งใดใช้สำหรับข้ามรอบปัจจุบันไปยังรอบถัดไปทันที?',1),
      (11,'SELECT','ผลลัพธ์ของ txt = \"Hello World\"; print(txt.upper()) คืออะไร?',1),
      (12,'SELECT','โครงสร้างข้อมูลใดใน Python ใช้เครื่องหมายวงเล็บเหลี่ยม [...] และแก้ไขสมาชิกภายในได้?',1),
      (13,'SELECT','จาก fruits = [\"apple\", \"banana\", \"cherry\"] คำสั่ง print(fruits[1]) จะแสดงผลอะไร?',1),
      (14,'SELECT','คำสงวนใดใช้สำหรับสร้างฟังก์ชันใน Python?',1),
      (15,'SELECT','ผลลัพธ์ของ def add_ten(n): return n + 10; print(add_ten(5)) คืออะไร?',1)");
    $items = [
      [1,'echo("Hello World")',0],[1,'print("Hello World")',1],[1,'console.log("Hello World")',0],
      [2,'int x = 5',0],[2,'x := 5',0],[2,'x = 5',1],
      [3,"<class 'str'>",1],[3,"<class 'int'>",0],[3,"<class 'text'>",0],
      [4,'// This is a comment',0],[4,'/* This is a comment */',0],[4,'# This is a comment',1],
      [5,'int("25")',1],[5,'str("25")',0],[5,'float("25")',0],
      [6,'/',0],[6,'%',1],[6,'//',0],
      [7,'b is greater than a',1],[7,'a is greater than b',0],[7,'เกิด Error เพราะไม่มีวงเล็บครอบเงื่อนไข',0],
      [8,'elseif',0],[8,'elif',1],[8,'else if',0],
      [9,'0, 1, 2',1],[9,'1, 2, 3',0],[9,'0, 1, 2, 3',0],
      [10,'break',0],[10,'continue',1],[10,'skip',0],
      [11,'hello world',0],[11,'HELLO WORLD',1],[11,'Hello World',0],
      [12,'List',1],[12,'Tuple',0],[12,'Set',0],
      [13,'apple',0],[13,'banana',1],[13,'cherry',0],
      [14,'function my_func():',0],[14,'def my_func():',1],[14,'create my_func():',0],
      [15,'5',0],[15,'10',0],[15,'15',1]
    ];
    $option = $db->prepare('INSERT INTO challenge_options (challenge_id,text,correct) VALUES (?,?,?)');
    foreach ($items as $item) $option->execute($item);
}

function current_user(): ?array {
    $database = db();
    if (empty($_SESSION['user_id'])) {
        $email = 'guest@lingo.local';
        $guest = $database->prepare('SELECT id FROM users WHERE email = ?');
        $guest->execute([$email]);
        $guestId = $guest->fetchColumn();

        if (!$guestId) {
            $database->prepare(
                'INSERT INTO users (name, email, password, active_course_id) VALUES (?, ?, ?, 1)'
            )->execute(['Guest learner', $email, password_hash('guest', PASSWORD_DEFAULT)]);
            $guestId = $database->lastInsertId();
        }

        $_SESSION['user_id'] = (int) $guestId;
    }
    $s = db()->prepare('SELECT * FROM users WHERE id = ?'); $s->execute([$_SESSION['user_id']]);
    return $s->fetch(PDO::FETCH_ASSOC) ?: null;
}
function require_user(): array { $u = current_user(); if (!$u) { header('Location: /?page=login'); exit; } return $u; }
function e(?string $text): string { return htmlspecialchars((string)$text, ENT_QUOTES, 'UTF-8'); }
function redirect(string $path): never { header('Location: ' . $path); exit; }
function flash(string $message, string $kind = 'success'): void { $_SESSION['flash'] = [$message, $kind]; }
function course_for_user(array $user): ?array { if (!$user['active_course_id']) return null; $s=db()->prepare('SELECT * FROM courses WHERE id=?');$s->execute([$user['active_course_id']]); return $s->fetch(PDO::FETCH_ASSOC) ?: null; }
function active_lesson(array $user): ?array {
    if (!$user['active_course_id']) return null;
    $sql = 'SELECT l.* FROM lessons l JOIN units u ON u.id=l.unit_id WHERE u.course_id=? AND EXISTS (SELECT 1 FROM challenges c WHERE c.lesson_id=l.id) AND EXISTS (SELECT 1 FROM challenges c LEFT JOIN challenge_progress p ON p.challenge_id=c.id AND p.user_id=? WHERE c.lesson_id=l.id AND COALESCE(p.completed,0)=0) ORDER BY u.sort_order,l.sort_order LIMIT 1';
    $s=db()->prepare($sql);$s->execute([$user['active_course_id'],$user['id']]); return $s->fetch(PDO::FETCH_ASSOC) ?: null;
}
function completed_lesson(array $user, int $lessonId): bool { $s=db()->prepare('SELECT COUNT(*) FROM challenges c LEFT JOIN challenge_progress p ON p.challenge_id=c.id AND p.user_id=? WHERE c.lesson_id=? AND COALESCE(p.completed,0)=0');$s->execute([$user['id'],$lessonId]); return (int)$s->fetchColumn()===0; }
