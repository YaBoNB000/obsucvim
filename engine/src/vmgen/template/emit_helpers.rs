use crate::rng::Rng;
use crate::vmgen::isa::fold_key_nl;

pub(super) fn lua_dstr(bytes: &[u8]) -> String {
	let mut s = String::from("\"");
	for &b in bytes {
		s.push_str(&format!("\\{b:03}"));
	}
	s.push('"');
	s
}

pub(super) fn obf_num(n: u64, rng: &mut Rng) -> String {
	let nv = n as i64;
	match rng.int(0, 2) {
		0 => {
			let x = rng.int(0, 1_099_511_627_775) as i64;
			let y = rng.int(0, 1_099_511_627_775) as i64;
			let z = x + y - nv;
			format!("({} + {} - {})", x, y, z)
		}
		1 => {
			let a = rng.int(100, 999_999) as i64;
			let m = rng.int(17, 9_999) as i64;
			let b = rng.int(1_000, 999_999_999) as i64;
			let c = a * m + b - nv;
			format!("({} * {} + {} - {})", a, m, b, c)
		}
		_ => {
			let x = rng.int(0, 1_099_511_627_775) as i64;
			let y = rng.int(0, 1_099_511_627_775) as i64;
			let z = nv - x + y;
			format!("({} - {} + {})", x, y, z)
		}
	}
}


pub(super) const KEY_MOD: i64 = 268_435_456;

pub(super) struct KeyEmitter<'a> {
	carrier_lengths: &'a [usize],
}

impl<'a> KeyEmitter<'a> {
	pub(super) fn new(carrier_lengths: &'a [usize]) -> KeyEmitter<'a> {
		// invariant: the only caller passes program.fns (one carrier per function incl. main), which is never empty
		assert!(!carrier_lengths.is_empty(), "KeyEmitter needs the main carrier");
		KeyEmitter { carrier_lengths }
	}

	pub(super) fn key_expr(
		&mut self,
		key: i64,
		anchor: Option<(&str, i64)>,
		rng: &mut Rng,
	) -> String {
		self.key_expr_with_data(key, anchor, "FN", rng)
	}

	pub(super) fn key_expr_with_data(
		&mut self,
		key: i64,
		anchor: Option<(&str, i64)>,
		data_expr: &str,
		rng: &mut Rng,
	) -> String {
		let key = key.rem_euclid(KEY_MOD);
		let anchor_value = anchor.map(|(_, value)| value).unwrap_or(0).rem_euclid(KEY_MOD);
		let anchor_expr = anchor.map(|(expr, _)| expr).unwrap_or("0");

		let (seed, mul, step, bias, encoded) = loop {
			let seed = rng.int(0, KEY_MOD - 1);
			let mul = rng.int(257, 65_535);
			let step = rng.int(1, 65_535);
			let bias = rng.int(0, KEY_MOD - 1);
			let mut state = (seed + anchor_value) % KEY_MOD;
			for (index, &length) in self.carrier_lengths.iter().enumerate() {
				state = (state * mul
					+ length as i64
					+ (index as i64 + 1) * step
					+ bias)
					% KEY_MOD;
			}
			let encoded = (key - state).rem_euclid(KEY_MOD);
			if state != 0
				&& encoded != key
				&& seed != key
				&& mul != key
				&& step != key
				&& bias != key
			{
				break (seed, mul, step, bias, encoded);
			}
		};

		// V19 R6-a（指纹熔断）：KeyEmitter 文本模板家族化——同一状态递推以
		// 4 种方言 + 随机局部名发射，消灭「(function(d) local s=(NUM+…」
		// 跨件恒定正则锚点（L0/L2 失守根因之一）。四种方言数学上严格同态
		// （加法模 M 可交换/可结合；repeat 的 #d==0 边界与 for 零迭代等价），
		// Rust 侧镜像（上方 state 递推）不变。
		let vn_p = ["d", "p", "v"][rng.int(0, 2) as usize];
		let vn_s = ["s", "k", "w", "q"][rng.int(0, 3) as usize];
		let vn_i = ["i", "j", "n"][rng.int(0, 2) as usize];
		let m = KEY_MOD;
		match rng.int(0, 3) {
			0 => format!(
				"(function({p}) local {s}=({seed}+({anchor}))%{m} for {i}=1,#{p} do {s}=({s}*{mul}+#{p}[{i}]+{i}*{step}+{bias})%{m} end return ({enc}+{s})%{m} end)({data})",
				p = vn_p, s = vn_s, i = vn_i, m = m,
				seed = seed, anchor = anchor_expr, mul = mul, step = step,
				bias = bias, enc = encoded, data = data_expr,
			),
			1 => format!(
				"(function({p}) local {s}=({seed}+({anchor}))%{m} local {i}=1 while {i}<=#{p} do {s}=(({s}*{mul})+({bias}+{i}*{step}+#{p}[{i}]))%{m} {i}={i}+1 end return ({s}+({enc}))%{m} end)({data})",
				p = vn_p, s = vn_s, i = vn_i, m = m,
				seed = seed, anchor = anchor_expr, mul = mul, step = step,
				bias = bias, enc = encoded, data = data_expr,
			),
			2 => format!(
				"(function({p}) local {s}=(({anchor})+({seed}))%{m} for {i}=1,#{p} do {s}=({s}*{mul}+#{p}[{i}])%{m} {s}=({s}+{i}*{step}+{bias})%{m} end return ({enc}+({s}))%{m} end)({data})",
				p = vn_p, s = vn_s, i = vn_i, m = m,
				seed = seed, anchor = anchor_expr, mul = mul, step = step,
				bias = bias, enc = encoded, data = data_expr,
			),
			_ => format!(
				"(function({p}) local {i}=0 local {s}=({seed}+({anchor}))%{m} repeat {i}={i}+1 if {i}<=#{p} then {s}=({i}*{step}+({s}*{mul}+(#{p}[{i}]+{bias})))%{m} end until {i}>=#{p} return (({enc})+{s})%{m} end)({data})",
				p = vn_p, s = vn_s, i = vn_i, m = m,
				seed = seed, anchor = anchor_expr, mul = mul, step = step,
				bias = bias, enc = encoded, data = data_expr,
			),
		}
	}

	pub(super) fn dead_zero(&mut self, rng: &mut Rng) -> String {
		self.key_expr(0, None, rng)
	}
}

pub(super) fn boot_names_block(rng: &mut Rng, names: &[(&str, &str)], obf_num: &dyn Fn(i64, &mut Rng) -> String) -> String {
	let mut pool: Vec<u8> = Vec::new();
	for (_v, name) in names {
		for &b in name.as_bytes() {
			if !pool.contains(&b) {
				pool.push(b);
			}
		}
	}
	let nbd_seed = rng.int(1_048_576, 268_435_455);
	let nbd_m = (rng.int(1_048_577, 33_000_001) | 1) as i64;
	let nbd_c = rng.int(1_048_576, 268_435_455);
	let mut st = nbd_seed as u64;
	let mut arr: Vec<u8> = Vec::new();
	// V19 R5-a：boot 名池链非线性折叠 + 明文级联（NBr 携带前一明文字节）。
	let mut prev: u64 = 0;
	for &b in &pool {
		st = (nbd_m as u64 * st + nbd_c as u64 + prev) % 268_435_456;
		let f = fold_key_nl(st) as u64;
		arr.push(((b as u64 + f) % 256) as u8);
		prev = b as u64;
	}
	let ta = "NBa";
	let mut out = format!(
		"local {} = {{{}}}\n",
		ta,
		arr.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
	);
	out.push_str(&format!(
		"local NBs = {}\nlocal NBr = 0\nfor NBi = 1, {} do\n  NBs = ({} * NBs + {} + NBr) % 268435456\n  local NBx = (NBs + (NBs % 16384) * FLR(NBs / 16384)) % 268435456\n  NBx = (NBx * 257 + FLR(NBx / 65536)) % 268435456\n  {}[NBi] = ({}[NBi] - (((NBx % 256) + (FLR(NBx / 256) % 256) + (FLR(NBx / 65536) % 256) + FLR(NBx / 16777216)) % 256)) % 256\n  NBr = {}[NBi]\nend\n",
		obf_num(nbd_seed, rng),
		pool.len(),
		obf_num(nbd_m, rng),
		obf_num(nbd_c, rng),
		ta, ta, ta
	));
	for (v, name) in names {
		let idx: Vec<String> = name
			.bytes()
			.map(|b| {
				// invariant: `pool` is built from the very same static boot-name table this closure iterates, so every byte `b` is present
				format!(
					"{}[{}]",
					ta,
					pool.iter().position(|&x| x == b).unwrap() + 1
				)
			})
			.collect();
		out.push_str(&format!("local {} = CHAR({})\n", v, idx.join(", ")));
	}
	out
}

pub(super) fn sanitize_name(
	rng: &mut Rng,
	reserved: &std::collections::HashSet<String>,
	used: &std::collections::HashSet<String>,
) -> String {
	const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_";
	loop {
		let len = match rng.int(0, 99) {
			0..=59 => 2,
			60..=89 => 3,
			_ => 4,
		};
		let mut name = String::with_capacity(len);
		for k in 0..len {
			let pool = if k == 0 { &CHARS[..] } else { CHARS };
			name.push(pool[rng.int(0, pool.len() as i64 - 1) as usize] as char);
		}
		if !reserved.contains(&name) && !used.contains(&name) {
			return name;
		}
	}
}

pub const SH_M1: u64 = 67_108_859;
pub const SH_M2: u64 = 67_108_819;

pub(super) fn sanitize_frag(
	src: &str,
	rng: &mut Rng,
	map: &mut std::collections::HashMap<String, String>,
	reserved: &std::collections::HashSet<String>,
	used: &mut std::collections::HashSet<String>,
) -> String {
	static GLOBALS: &[&str] = &[
		"table", "string", "math", "bit32", "os", "debug", "buffer",
		"task", "coroutine", "utf8", "_G", "game", "workspace", "Instance",
		"Vector3", "Vector2", "Enum", "Random",
	];
	let is_global = |w: &str| GLOBALS.contains(&w);
	static RUNTIME_FIELDS: &[&str] = &["n"];
	let b = src.as_bytes();
	let mut out = String::with_capacity(src.len());
	let mut i = 0usize;
	let mut quote: Option<u8> = None;
	let mut escaped = false;
	let mut pending_space = false;
let mut prev_word: Option<String> = None;
let mut after_dot = false;
	while i < b.len() {
		let c = b[i];
		if let Some(q) = quote {
			out.push(c as char);
			if escaped {
				escaped = false;
			} else if c == b'\\' {
				escaped = true;
			} else if c == q {
				quote = None;
			}
			i += 1;
			continue;
		}
		match c {
			b'\'' | b'"' => {
				if pending_space {
					out.push(' ');
					pending_space = false;
				}
				quote = Some(c);
				out.push(c as char);
				prev_word = None;
				after_dot = false;
				i += 1;
			}
			b'-' if i + 1 < b.len() && b[i + 1] == b'-' => {
				while i < b.len() && b[i] != b'\n' {
					i += 1;
				}
				pending_space = true;
			}
			b'\n' | b'\r' | b' ' | b'\t' => {
				pending_space = true;
				i += 1;
			}
			b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
				let start = i;
				while i < b.len()
					&& (b[i].is_ascii_alphanumeric() || b[i] == b'_')
				{
					i += 1;
				}
				let word = &src[start..i];
				if pending_space {
					out.push(' ');
					pending_space = false;
				}
				let keep_field = RUNTIME_FIELDS.contains(&word)
					|| (after_dot
						&& prev_word.as_deref().map(is_global).unwrap_or(false));
				if reserved.contains(word) || keep_field {
					out.push_str(word);
				} else {
					if !map.contains_key(word) {
						let name = sanitize_name(rng, reserved, used);
						used.insert(name.clone());
						map.insert(word.to_string(), name);
					}
					out.push_str(&map[word]);
				}
				prev_word = Some(word.to_string());
				after_dot = false;
			}
			_ => {
				if pending_space {
					out.push(' ');
					pending_space = false;
				}
				out.push(c as char);
				after_dot = c == b':' || (c == b'.' && b.get(i + 1) != Some(&b'.') && (i == 0 || b[i - 1] != b'.'));
				if !after_dot {
					prev_word = None;
				}
				i += 1;
			}
		}
	}
	out
}


