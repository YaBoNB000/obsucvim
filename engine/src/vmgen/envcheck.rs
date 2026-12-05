
use crate::rng::Rng;

const MOD: i64 = 268_435_456;

fn mul(rng: &mut Rng) -> i64 {
	rng.int(17, 65_521) | 1
}

fn esc(bytes: &[u8]) -> String {
	bytes
		.iter()
		.map(|b| format!("\\{b}"))
		.collect::<Vec<_>>()
		.join("")
}

fn g_arith(rng: &mut Rng) -> String {
	let a = rng.int(0, 4_294_967_295);
	let b = rng.int(0, 4_294_967_295);
	let e_xor = a ^ b;
	let c = rng.int(0, 4_294_967_295);
	let d2 = rng.int(0, 4_294_967_295);
	let e_and = c & d2;
	format!(
		"local a1=select(\"#\",\"h\",nil,\"t\") d=(d*{p1}+(a1-3))%{m}
local a2=(-17)%5 d=(d*{p2}+(a2-3))%{m}
local a3=math.floor(-1.25) d=(d*{p3}+(a3+2))%{m}
local a4=bit32.bxor({a},{b}) d=(d*{p4}+(a4-{e_xor}))%{m}
local a5=bit32.band({c},{d2}) d=(d*{p5}+(a5-{e_and}))%{m}",
		p1 = mul(rng),
		p2 = mul(rng),
		p3 = mul(rng),
		p4 = mul(rng),
		p5 = mul(rng),
		m = MOD,
		a = a,
		b = b,
		e_xor = e_xor as i64,
		c = c,
		d2 = d2,
		e_and = e_and as i64,
	)
}

fn g_string(rng: &mut Rng) -> String {
	let n = rng.int(2, 5);
	format!(
		"local s1=string.char(65,0,90) local k1=(s1==\"\\65\\0\\90\")
d=(d*{p1}+(k1 and 0 or 1))%{m}
local s2=string.sub(\"abcdef\",2,-2) d=(d*{p2}+(s2==\"bcde\" and 0 or 1))%{m}
local s3=string.rep(\"xy\",{n}) d=(d*{p3}+(s3==\"{rep}\" and 0 or 1))%{m}
local n1=#s1 d=(d*{p4}+(n1-3))%{m}
local b1=string.byte(s1,2) d=(d*{p5}+b1)%{m}",
		p1 = mul(rng),
		p2 = mul(rng),
		p3 = mul(rng),
		p4 = mul(rng),
		p5 = mul(rng),
		m = MOD,
		n = n,
		rep = "xy".repeat(n as usize),
	)
}

fn g_meta(rng: &mut Rng) -> String {
	format!(
		"local mt={{__index=function() return \"AA\" end,__add=function(x,y) return x.v+y.v end,__tostring=function() return \"o\" end}}
local t1=setmetatable({{v=13}},mt) local t2=setmetatable({{v=7}},mt)
local k2=(t1.zz==\"AA\" and (t1+t2)==20 and tostring(t1)==\"o\" and rawequal(t1,t1) and not rawequal(t1,t2) and t1.v==13 and rawget(t1,\"zz\")==nil)
d=(d*{p1}+(k2 and 0 or 1))%{m}
local cl={{}} for i=1,3 do local c=i*10 cl[i]=function(x) c=c+x return c end end
local k3=(cl[1](4)==14 and cl[1](2)==16 and cl[2](1)==21 and cl[3](0)==30)
d=(d*{p2}+(k3 and 0 or 1))%{m}",
		p1 = mul(rng),
		p2 = mul(rng),
		m = MOD,
	)
}

fn g_buffer(rng: &mut Rng) -> String {
	let mut bytes = [0u8; 4];
	for b in bytes.iter_mut() {
		*b = rng.int(1, 255) as u8;
	}
	let le16 = bytes[1] as i64 + (bytes[2] as i64) * 256;
	let le32 = bytes[0] as i64
		+ (bytes[1] as i64) * 256
		+ (bytes[2] as i64) * 65_536
		+ (bytes[3] as i64) * 16_777_216;
	let w16 = rng.int(0, 65_535);
	let w32 = rng.int(0, 4_294_967_295);
	let b0 = w16 % 256;
	let b1 = w16 / 256;
	let b2 = w32 % 256;
	let b5 = w32 / 16_777_216;
	let f64 = [0.5, 1.5, -0.25, 0.75, 123.5][rng.int(0, 4) as usize];
	let bits = rng.int(1, 31);
	format!(
		"local okb=true
local bf=buffer.fromstring(\"{esc}\")
okb=okb and buffer.len(bf)==4 and buffer.readu8(bf,0)=={r0} and buffer.readu8(bf,3)=={r3}
okb=okb and buffer.readu16(bf,1)=={le16} and buffer.readu32(bf,0)=={le32}
okb=okb and buffer.tostring(bf)==\"{esc}\"
local bw=buffer.create(8) buffer.writeu16(bw,0,{w16}) buffer.writeu32(bw,2,{w32})
okb=okb and buffer.readu8(bw,0)=={b0} and buffer.readu8(bw,1)=={b1}
okb=okb and buffer.readu8(bw,2)=={b2} and buffer.readu8(bw,5)=={b5}
buffer.writef64(bw,0,{f64}) okb=okb and buffer.readf64(bw,0)=={f64}
buffer.writestring(bw,0,\"Az\") okb=okb and buffer.readstring(bw,0,2)==\"Az\"
buffer.fill(bw,0,7,4) okb=okb and buffer.readu8(bw,0)==7 and buffer.readu8(bw,3)==7
local bb=buffer.create(4) buffer.writebits(bb,3,5,{bits}) okb=okb and buffer.readbits(bb,3,5)=={bits}
local bc=buffer.fromstring(\"Az\") buffer.copy(bc,0,bf,0,2) okb=okb and buffer.tostring(bc)==\"{e2}\"
okb=okb and not pcall(buffer.readu8,bf,99) and not pcall(buffer.writeu8,bw,-1,0) and not pcall(buffer.readstring,bf,3,2)
d=(d*{p}+(okb and 0 or 1))%{m}",
		esc = esc(&bytes),
		e2 = esc(&bytes[..2]),
		r0 = bytes[0],
		r3 = bytes[3],
		le16 = le16,
		le32 = le32,
		w16 = w16,
		w32 = w32,
		b0 = b0,
		b1 = b1,
		b2 = b2,
		b5 = b5,
		f64 = f64,
		bits = bits,
		p = mul(rng),
		m = MOD,
	)
}

fn g_freeze(rng: &mut Rng) -> String {
	format!(
		"local okf=type(table.freeze)==\"function\"
local fz=table.freeze({{}}) local fo=pcall(function() fz[1]=1 end)
okf=okf and not fo
d=(d*{p}+(okf and 0 or 1))%{m}",
		p = mul(rng),
		m = MOD,
	)
}

fn g_coroutine(rng: &mut Rng) -> String {
	let n = rng.int(3, 8);
	format!(
		"local okr=true
local co=coroutine.create(function(x) local y=coroutine.yield(x+1) return y+2 end)
local y1,y2=coroutine.resume(co,9) local y3,y4=coroutine.resume(co,11)
okr=y1 and y2==10 and y3 and y4==13 and coroutine.status(co)==\"dead\"
local cn=0 local co2=coroutine.create(function() for i=1,{n} do coroutine.yield(i) end end)
for i=1,{n} do local ro,vo=coroutine.resume(co2) if ro and vo==i then cn=cn+1 end end
okr=okr and cn=={n} and coroutine.close(co2)
d=(d*{p}+(okr and 0 or 1))%{m}",
		n = n,
		p = mul(rng),
		m = MOD,
	)
}

fn g_compile(rng: &mut Rng) -> String {
	let a = rng.int(1, 999);
	let b = rng.int(1, 999);
	format!(
		"local okl=true
local f1=loadstring(\"return {a}, nil, {b}\")
okl=type(f1)==\"function\" and select(\"#\",f1())==3 and select(3,f1())=={b}
local f2,e2=loadstring(\"local =\")
okl=okl and f2==nil and type(e2)==\"string\"
d=(d*{p}+(okl and 0 or 1))%{m}",
		a = a,
		b = b,
		p = mul(rng),
		m = MOD,
	)
}


/// Plaintext-surface repair: the probe is spliced into artifacts, so its
/// vocabulary must not survive as readable Lua. `seal_probe` rewrites the
/// generated source to numeric char codes before it reaches the template:
/// string literals become `C(<codes>)`, library dot access becomes
/// `lib[C(<codes>)]`, bare globals become environment lookups
/// `E[C(<codes>)]`, and metamethod constructor keys become `[C(<codes>)]`.
/// The factory header binds `C` (string.char via the `("")` anchor) and
/// `E` (the global environment table), so sealed probes observe exactly
/// the same host objects as the readable form did.
fn codes_expr(s: &str) -> String {
	let codes: Vec<String> = s.bytes().map(|b| b.to_string()).collect();
	format!("C({})", codes.join(","))
}

fn is_ident_start(c: char) -> bool {
	c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
	c.is_ascii_alphanumeric() || c == '_'
}

fn seal_probe(src: &str) -> String {
	// 1. String literals -> C(<byte codes>); decode Lua escapes.
	// Both double- and single-quoted literals are sealed.
	let chars: Vec<char> = src.chars().collect();
	let mut out = String::new();
	let mut i = 0;
	while i < chars.len() {
		if chars[i] != '"' && chars[i] != '\'' {
			out.push(chars[i]);
			i += 1;
			continue;
		}
		let quote = chars[i];
		i += 1;
		let mut bytes: Vec<u8> = Vec::new();
		while i < chars.len() && chars[i] != quote {
			if chars[i] == '\\' && i + 1 < chars.len() {
				let n = chars[i + 1];
				if n.is_ascii_digit() {
					let mut j = i + 1;
					let mut num = String::new();
					while j < chars.len() && chars[j].is_ascii_digit() && num.len() < 3 {
						num.push(chars[j]);
						j += 1;
					}
					bytes.push(num.parse::<u32>().unwrap_or(0) as u8);
					i = j;
				} else {
					bytes.push(match n {
						'n' => b'\n',
						't' => b'\t',
						'r' => b'\r',
						_ => n as u8,
					});
					i += 2;
				}
			} else {
				let mut buf = [0u8; 4];
				bytes.extend_from_slice(chars[i].encode_utf8(&mut buf).as_bytes());
				i += 1;
			}
		}
		i += 1; // closing quote
		let codes: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
		out.push_str(&format!("C({})", codes.join(",")));
	}

	// 2. Token scan: metamethod constructor keys -> [C(<codes>)] and
	// dot access lib.member -> lib[C(<codes>)].
	//
	// A metamethod name is rewritten only in constructor-key position:
	// the previous significant char is not '.' (so `mt.__index = f`
	// field assignment is left alone) and, after arbitrary whitespace,
	// a lone '=' follows (so `x == __index` or a bare value reference
	// is left alone). Whitespace-insensitive matching replaces the old
	// literal `__index=` / `__index =` string replaces, which missed
	// multi-space and newline layouts.
	const METAMETHODS: [&str; 19] = [
		"__index", "__newindex", "__add", "__sub", "__mul", "__div", "__mod",
		"__pow", "__unm", "__len", "__concat", "__lt", "__le", "__eq",
		"__call", "__tostring", "__metatable", "__iter", "__mode",
	];
	let chars: Vec<char> = out.chars().collect();
	let mut out2 = String::new();
	let mut i = 0;
	while i < chars.len() {
		if is_ident_start(chars[i]) {
			let mut j = i;
			while j < chars.len() && is_ident_char(chars[j]) {
				j += 1;
			}
			let word: String = chars[i..j].iter().collect();
			if METAMETHODS.contains(&word.as_str()) {
				let prev = out2.chars().rev().find(|c| !c.is_whitespace());
				let mut k = j;
				while k < chars.len() && chars[k].is_whitespace() {
					k += 1;
				}
				if prev != Some('.')
					&& k < chars.len()
					&& chars[k] == '='
					&& (k + 1 >= chars.len() || chars[k + 1] != '=')
				{
					out2.push('[');
					out2.push_str(&codes_expr(&word));
					out2.push(']');
					i = j;
					continue;
				}
			}
			// Only known library tables get sealed members: user fields
			// (x.v, t1.zz) must stay dot access so sanitize_frag renames
			// them consistently with table-constructor keys ({v=13}).
			const LIBS: [&str; 6] = ["bit32", "buffer", "string", "table", "math", "coroutine"];
			if LIBS.contains(&word.as_str())
				&& j + 1 < chars.len() && chars[j] == '.' && is_ident_start(chars[j + 1]) {
				let mut k = j + 1;
				while k < chars.len() && is_ident_char(chars[k]) {
					k += 1;
				}
				let member: String = chars[j + 1..k].iter().collect();
				out2.push_str(&word);
				out2.push('[');
				out2.push_str(&codes_expr(&member));
				out2.push(']');
				i = k;
			} else {
				out2.push_str(&word);
				i = j;
			}
		} else {
			out2.push(chars[i]);
			i += 1;
		}
	}

	// 4. Bare globals -> E[C(<codes>)].
	const GLOBALS: [&str; 21] = [
		"bit32", "buffer", "string", "table", "math", "coroutine", "loadstring",
		"load", "select", "pcall", "xpcall", "setmetatable", "getmetatable",
		"rawequal", "rawget", "rawset", "tostring", "tonumber", "type", "error",
		"next",
	];
	let chars: Vec<char> = out2.chars().collect();
	let mut out3 = String::new();
	let mut i = 0;
	while i < chars.len() {
		if is_ident_start(chars[i]) {
			let mut j = i;
			while j < chars.len() && is_ident_char(chars[j]) {
				j += 1;
			}
			let word: String = chars[i..j].iter().collect();
			if GLOBALS.contains(&word.as_str()) {
				out3.push_str("E[");
				out3.push_str(&codes_expr(&word));
				out3.push(']');
			} else {
				out3.push_str(&word);
			}
			i = j;
		} else {
			out3.push(chars[i]);
			i += 1;
		}
	}
	out3
}

pub fn build(rng: &mut Rng) -> String {
	let mut groups = vec![
		g_arith(rng),
		g_string(rng),
		g_meta(rng),
		g_buffer(rng),
		g_freeze(rng),
		g_coroutine(rng),
		g_compile(rng),
	];
	rng.shuffle(&mut groups);
	let mut out = String::from(
		// The probe must validate the environment the payload will actually
		// run in: the CHUNK environment (getfenv(1) from inside the factory),
		// not the thread environment (getfenv(0)).  A harness that swaps the
		// chunk env (setfenv) otherwise leaves the probe reading pristine
		// real libraries while the payload executes against the mocked ones,
		// silently disarming every library challenge below.  This mirrors
		// the prim bootstrap's _BENV = _BGFE(1) decision.
		"return function()\nlocal C = (\"\")[\"char\"] local E = getfenv(1)\n",
	);
	let mut rest = String::new();
	rest.push_str(
		"local r1=bit32 local r2=buffer local r3=string local r4=table 
local r5=math local r6=coroutine local r7=loadstring local r8=select 
local r9=pcall local r10=setmetatable local r11=rawequal local r12=rawget 
local r13=tostring local r14=bit32.bxor local r15=buffer.create 
local r16=string.byte local r17=coroutine.resume\n",
	);
	out.push_str("local d=0\n");
	for g in &groups {
		rest.push_str(g);
		rest.push('\n');
	}
	rest.push_str(&format!(
		"local q1=(bit32==r1 and buffer==r2 and string==r3 and table==r4 and math==r5 
and coroutine==r6 and loadstring==r7 and select==r8 and pcall==r9 and setmetatable==r10 
and rawequal==r11 and rawget==r12 and tostring==r13 and bit32.bxor==r14 
and buffer.create==r15 and string.byte==r16 and coroutine.resume==r17)\n
d=(d*{p}+(q1 and 0 or 1))%{m}\n",
		p = mul(rng),
		m = MOD,
	));
	rest.push_str("return d\nend");
	out.push_str(&seal_probe(&rest));
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn factory_shape_is_stable() {
		let mut rng = Rng::new(20261011);
		let src = build(&mut rng);
		assert!(src.starts_with("return function()\n"));
		assert!(src.ends_with("return d\nend"));
		for needle in [
			"E[C(115,101,108,101,99,116)](C(35)",
			"E[C(98,105,116,51,50)][C(98,120,111,114)](",
			"E[C(98,117,102,102,101,114)][C(102,114,111,109,115,116,114,105,110,103)](",
			"E[C(116,97,98,108,101)][C(102,114,101,101,122,101)]",
			"E[C(99,111,114,111,117,116,105,110,101)][C(99,114,101,97,116,101)](",
			"E[C(108,111,97,100,115,116,114,105,110,103)](",
			"E[C(114,97,119,101,113,117,97,108)](t1,t1)",
		] {
			assert!(src.contains(needle), "missing sealed probe form: {needle}");
		}
		for readable in [
			"bit32.bxor", "buffer.fromstring", "string.char", "coroutine.create",
			"loadstring(\"", "__index=", "__add=", "__tostring=",
			"\"abcdef\"", "\"function\"", "\"dead\"",
		] {
			assert!(!src.contains(readable), "readable probe text survived: {readable}");
		}
		for banned in ["rawget(t1,\"v\")", "==\"zz\"", "return k end"] {
			assert!(!src.contains(banned), "rename-unsafe pattern: {banned}");
		}
		let capture_count = src
			.match_indices("local r")
			.filter(|(i, _)| src[*i + 7..].chars().next().is_some_and(|c| c.is_ascii_digit()))
			.count();
		assert_eq!(capture_count, 17, "exactly 17 identity captures expected");
		for m in ["local y1,y2=", "local y3,y4="] {
			assert!(src.contains(m), "coroutine locals must not shadow captures");
		}
		let mut rng2 = Rng::new(20261011);
		assert_eq!(src, build(&mut rng2));
	}

	#[test]
	fn seal_probe_handles_single_quotes_and_spaced_metamethod_keys() {
		let sealed = seal_probe(
			"local a = 'abc'\nlocal mt = {\n\t__index\n\t\t= f,\n\t__add = g,\n}\nx.v = 1\nlocal w = t1.zz\nlocal u = mt.__index\n",
		);
		assert!(!sealed.contains("'abc'"), "single-quoted literal survived: {sealed}");
		assert!(sealed.contains("C(97,98,99)"), "single-quoted literal not sealed: {sealed}");
		assert!(
			sealed.contains("[C(95,95,105,110,100,101,120)]"),
			"spaced __index constructor key not sealed: {sealed}"
		);
		assert_eq!(
			sealed.matches("__index").count(),
			1,
			"only the field-position mt.__index may survive: {sealed}"
		);
		assert!(!sealed.contains("__add"), "readable __add survived: {sealed}");
		// User fields must stay dot access for sanitize_frag renaming,
		// including a metamethod name used as a field (mt.__index).
		assert!(sealed.contains("x.v = 1"), "user field rewritten: {sealed}");
		assert!(sealed.contains("t1.zz"), "user field rewritten: {sealed}");
		assert!(sealed.contains("mt.__index"), "field-position metamethod rewritten: {sealed}");
	}

	#[test]
	fn generic_check_excludes_roblox_and_executor_apis() {
		let src = build(&mut Rng::new(20261011));
		for banned in [
			"Enum.",
			"Random.new",
			"task.spawn",
			"Instance.new",
			"clonefunction",
			"identifyexecutor",
			"checkcaller",
		] {
			assert!(!src.contains(banned), "generic check leaked {banned}");
		}
	}

	#[test]
	fn randomization_varies_across_seeds() {
		let a = build(&mut Rng::new(1));
		let b = build(&mut Rng::new(2));
		assert_ne!(a, b);
	}
}
