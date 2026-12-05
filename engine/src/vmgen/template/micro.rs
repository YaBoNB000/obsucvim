use crate::rng::Rng;
use crate::vmgen::isa;
use crate::vmgen::strpool::StrPool;
#[cfg(test)]
use super::OP_NAMES;

pub(super) const M_READ_V: usize = 0;
pub(super) const M_WRITE_V: usize = 1;
pub(super) const M_READ_C: usize = 2;
pub(super) const M_NOT: usize = 3;
pub(super) const M_NEW_TABLE: usize = 4;
pub(super) const M_GET_GLOBAL: usize = 5;
pub(super) const M_SET_GLOBAL: usize = 6;
pub(super) const M_READ_UP: usize = 7;
pub(super) const M_CELL_GET: usize = 8;
pub(super) const M_CELL_SET: usize = 9;
pub(super) const M_VARGC: usize = 10;
pub(super) const M_SET_PC: usize = 11;
pub(super) const M_BRANCH_FALSE: usize = 12;
pub(super) const M_BRANCH_TRUE: usize = 13;
pub(super) const M_ADD: usize = 14;
pub(super) const M_SUB: usize = 15;
pub(super) const M_MUL: usize = 16;
pub(super) const M_DIV: usize = 17;
pub(super) const M_MOD: usize = 18;
pub(super) const M_POW: usize = 19;
pub(super) const M_IDIV: usize = 20;
pub(super) const M_UNM: usize = 21;
pub(super) const M_LEN: usize = 22;
pub(super) const M_CONCAT: usize = 23;
pub(super) const M_LT: usize = 24;
pub(super) const M_LE: usize = 25;
pub(super) const M_GT: usize = 26;
pub(super) const M_GE: usize = 27;
pub(super) const M_EQ: usize = 28;
pub(super) const M_NE: usize = 29;
pub(super) const M_LOAD_NIL_RANGE: usize = 30;
pub(super) const M_TABN: usize = 31;
pub(super) const M_VARG_TABLE: usize = 32;
pub(super) const M_VARG_TABN: usize = 33;
pub(super) const M_CLOSURE: usize = 34;
pub(super) const M_GET_TABLE: usize = 35;
pub(super) const M_SET_TABLE: usize = 36;
pub(super) const M_NOP: usize = 37;
pub(super) const M_MKSTR: usize = 38;
pub(super) const M_RETURN: usize = 39;
pub(super) const M_CALL: usize = 40;
pub(super) const M_CALLE: usize = 41;
pub(super) const M_CALLM: usize = 42;
pub(super) const M_CALLT: usize = 43;
pub(super) const M_POST_CALL: usize = 44;
pub(super) const M_POST_CALLE: usize = 45;
pub(super) const M_POST_CALLM: usize = 46;
pub(super) const M_POST_CALLT: usize = 47;
pub(super) const M_LOAD_STR: usize = 48;
pub(super) const M_FUSE_LOAD_K: usize = 49;
pub(super) const M_FUSE_MOVE: usize = 50;
pub(super) const M_FUSE_NEW_TABLE: usize = 51;
pub(super) const M_FUSE_NOT: usize = 52;
pub(super) const M_FUSE_GET_UP: usize = 53;
pub(super) const M_FUSE_SET_UP: usize = 54;
pub(super) const M_FUSE_VARGC: usize = 55;
pub(super) const M_FUSE_BRANCH_FALSE: usize = 56;
pub(super) const M_FUSE_BRANCH_TRUE: usize = 57;
pub(super) const M_FUSE_VARARG_TABLE: usize = 58;
pub(super) const M_CANARY: usize = 59;
pub(super) const M_READ_CK: usize = 60;
pub(super) const M_SUPER_BASE: usize = 61;
pub(super) const MICRO_SUPER_NAMES: [&str; 23] = [
	"LoadStr", "GetGlobal", "SetGlobal", "Add", "Sub", "Mul", "Div", "Mod", "Pow", "Idiv",
	"Unm", "Len", "Concat", "Lt", "Le", "Gt", "Ge", "Eq", "Ne", "TabN", "VarArgTabN",
	"GetTab", "SetTab",
];
pub(super) const M_COUNT: usize = M_SUPER_BASE + MICRO_SUPER_NAMES.len();

pub(super) struct MicroLits {
	number: String,
	string: String,
	boolean: String,
	nil: String,
	function: String,
	table_: String,
	index: String,
	newindex: String,
	_char_: String,
	_byte_: String,
	canary_a: String,
	canary_abc: String,
	canary_z: String,
	canary_char: String,
	canary_byte: String,
	empty: String,
	add: String,
	add_op: String,
	sub: String,
	sub_op: String,
	mul: String,
	mul_op: String,
	div: String,
	div_op: String,
	mod_: String,
	mod_op: String,
	pow: String,
	pow_op: String,
	idiv: String,
	idiv_op: String,
	idiv_fallback: String,
	unm: String,
	len: String,
	concat: String,
	lt: String,
	lt_op: String,
	le: String,
	le_op: String,
	gt_op: String,
	ge_op: String,
	eq: String,
	arith_msg: String,
	arith_open: String,
	arith_on: String,
	arith_and: String,
	unm_msg: String,
	luau_target: bool,
	compare_msg: String,
	concat_msg: String,
	index_msg: String,
	index_with_msg: String,
	index_quote: String,
	compare_space: String,
	value_msg: String,
	with_msg: String,
	mk1: u16,
	mk2: u16,
}

impl MicroLits {
	pub(super) fn new(pool: &mut StrPool, mk: (u16, u16), include_loadstr: bool, luau_target: bool) -> MicroLits {
		MicroLits {
			number: pool.lit("number"),
			string: pool.lit("string"),
			boolean: pool.lit("boolean"),
			nil: pool.lit("nil"),
			function: pool.lit("function"),
			table_: pool.lit("table"),
			index: pool.lit("__index"),
			newindex: pool.lit("__newindex"),
			_char_: pool.lit("char"),
			_byte_: if include_loadstr { pool.lit("byte") } else { String::new() },
			canary_a: pool.lit("A"),
			canary_abc: pool.lit("abc"),
			canary_z: pool.lit("Z"),
			canary_char: pool.lit("char"),
			canary_byte: pool.lit("byte"),
			empty: pool.lit(""),
			add: pool.lit("__add"),
			add_op: pool.lit("add"),
			sub: pool.lit("__sub"),
			sub_op: pool.lit("sub"),
			mul: pool.lit("__mul"),
			mul_op: pool.lit("mul"),
			div: pool.lit("__div"),
			div_op: pool.lit("div"),
			mod_: pool.lit("__mod"),
			mod_op: pool.lit("mod"),
			pow: pool.lit("__pow"),
			pow_op: pool.lit("pow"),
			idiv: pool.lit("__idiv"),
			idiv_op: pool.lit("idiv"),
			idiv_fallback: if luau_target { "ou // ow" } else { "FLOOR(ou/ow)" }.to_string(),
			unm: pool.lit("__unm"),
			len: pool.lit("__len"),
			concat: pool.lit("__concat"),
			lt: pool.lit("__lt"),
			lt_op: pool.lit("<"),
			le: pool.lit("__le"),
			le_op: pool.lit("<="),
			gt_op: pool.lit(">"),
			ge_op: pool.lit(">="),
			eq: pool.lit("__eq"),
			arith_msg: pool.lit("attempt to perform arithmetic on a "),
			arith_open: pool.lit("attempt to perform arithmetic ("),
			arith_on: pool.lit(") on "),
			arith_and: pool.lit(" and "),
			unm_msg: pool.lit("attempt to perform arithmetic (unm) on "),
			luau_target,
			compare_msg: pool.lit("attempt to compare "),
			concat_msg: pool.lit("attempt to concatenate "),
			index_msg: pool.lit("attempt to index "),
			index_with_msg: pool.lit(" with '"),
			index_quote: pool.lit("'"),
			compare_space: pool.lit(" "),
			value_msg: pool.lit(" value"),
			with_msg: pool.lit(" with "),
			mk1: mk.0,
			mk2: mk.1,
		}
	}
}

#[derive(Clone)]
pub(super) struct MicroShard {
	pub(super) codes: [u8; M_COUNT],
	pub(super) field_perm: [usize; 3],
	pub(super) _shape: u8,
}

pub(super) fn new_micro_shard(rng: &mut Rng, shape: u8) -> MicroShard {
	let mut pool: Vec<u8> = (7..=250).collect();
	rng.shuffle(&mut pool);
	// invariant: M_COUNT is a compile-time constant (M_SUPER_BASE + MICRO_SUPER_NAMES.len(), < 244) and the pool is a fixed 244-entry range
	let codes: [u8; M_COUNT] = pool[..M_COUNT].try_into().unwrap();
	let mut fp = vec![0usize, 1, 2];
	rng.shuffle(&mut fp);
	MicroShard {
		codes,
		field_perm: [fp[0], fp[1], fp[2]],
		_shape: shape,
	}
}

pub(super) fn micro_primitive_recipe(name: &str) -> Option<Vec<(usize, u8, u8)>> {
	let p = match name {
		"LoadK" => vec![(M_FUSE_LOAD_K, 0, 0)],
		"LoadStr" => vec![(M_READ_C, 1, 2), (M_LOAD_STR, 1, 1), (M_WRITE_V, 1, 1)],
		"Move" => vec![(M_FUSE_MOVE, 0, 0)],
		"NewTab" => vec![(M_FUSE_NEW_TABLE, 0, 0)],
		"Not" => vec![(M_FUSE_NOT, 0, 0)],
		"GetGlobal" => vec![
			(M_READ_CK, 1, 2),
			(M_GET_GLOBAL, 2, 1),
			(M_WRITE_V, 1, 2),
		],
		"SetGlobal" => vec![(M_READ_C, 1, 2), (M_READ_V, 2, 1), (M_SET_GLOBAL, 1, 2)],
		"GetUp" => vec![(M_FUSE_GET_UP, 0, 0)],
		"SetUp" => vec![(M_FUSE_SET_UP, 0, 0)],
		"VarArgC" => vec![(M_FUSE_VARGC, 0, 0)],
		"Jmp" => vec![(M_SET_PC, 2, 0)],
		"Jf" => vec![(M_FUSE_BRANCH_FALSE, 0, 0)],
		"Jt" => vec![(M_FUSE_BRANCH_TRUE, 0, 0)],
		"Add" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_ADD, 3, 0), (M_WRITE_V, 1, 3)],
		"Sub" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_SUB, 3, 0), (M_WRITE_V, 1, 3)],
		"Mul" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_MUL, 3, 0), (M_WRITE_V, 1, 3)],
		"Div" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_DIV, 3, 0), (M_WRITE_V, 1, 3)],
		"Mod" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_MOD, 3, 0), (M_WRITE_V, 1, 3)],
		"Pow" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_POW, 3, 0), (M_WRITE_V, 1, 3)],
		"Idiv" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_IDIV, 3, 0), (M_WRITE_V, 1, 3)],
		"Unm" => vec![(M_READ_V, 1, 2), (M_UNM, 2, 1), (M_WRITE_V, 1, 2)],
		"Len" => vec![(M_READ_V, 1, 2), (M_LEN, 2, 1), (M_WRITE_V, 1, 2)],
		"Concat" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_CONCAT, 3, 0), (M_WRITE_V, 1, 3)],
		"Lt" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_LT, 3, 0), (M_WRITE_V, 1, 3)],
		"Le" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_LE, 3, 0), (M_WRITE_V, 1, 3)],
		"Gt" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_GT, 3, 0), (M_WRITE_V, 1, 3)],
		"Ge" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_GE, 3, 0), (M_WRITE_V, 1, 3)],
		"Eq" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_EQ, 3, 0), (M_WRITE_V, 1, 3)],
		"Ne" => vec![(M_READ_V, 1, 2), (M_READ_V, 2, 3), (M_NE, 3, 0), (M_WRITE_V, 1, 3)],
		"LoadNil" => vec![(M_LOAD_NIL_RANGE, 1, 2)],
		"TabN" => vec![
			(M_READ_V, 1, 1),
			(M_READ_V, 2, 2),
			(M_READ_V, 3, 3),
			(M_TABN, 0, 0),
			(M_WRITE_V, 2, 2),
		],
		"VarArgTab" => vec![(M_FUSE_VARARG_TABLE, 0, 0)],
		"VarArgTabN" => vec![
			(M_READ_V, 1, 1),
			(M_READ_V, 2, 2),
			(M_VARG_TABN, 0, 0),
			(M_WRITE_V, 2, 2),
		],
		"Closure" => vec![(M_CLOSURE, 1, 2)],
		"GetTab" => vec![
			(M_READ_V, 1, 2),
			(M_READ_V, 2, 3),
			(M_GET_TABLE, 3, 0),
			(M_WRITE_V, 1, 3),
		],
		"SetTab" => vec![
			(M_READ_V, 1, 1),
			(M_READ_V, 2, 2),
			(M_READ_V, 3, 3),
			(M_SET_TABLE, 0, 0),
		],
		"Canary" => vec![(M_CANARY, 0, 0)],
		"Nop" | "NopA" => vec![(M_NOP, 0, 0)],
		"MkStr" => vec![(M_MKSTR, 0, 0)],
		"Return" => vec![(M_RETURN, 0, 0)],
		_ => return None,
	};
	Some(p)
}

pub(super) fn micro_recipe(name: &str) -> Option<Vec<(usize, u8, u8)>> {
	let primitive = micro_primitive_recipe(name)?;
	if primitive.len() <= 1 {
		return Some(primitive);
	}
	// invariant: `name` comes from the static micro-op table and every multi-record primitive recipe has an entry in the static MICRO_SUPER_NAMES list (pinned by the template test `MICRO_SUPER_NAMES.contains(&name)`)
	let slot = MICRO_SUPER_NAMES
		.iter()
		.position(|candidate| *candidate == name)
		.unwrap_or_else(|| panic!("multi-record micro recipe missing superoperator: {name}"));
	Some(vec![(M_SUPER_BASE + slot, 0, 0)])
}

pub(super) fn micro_call_recipe(name: &str) -> Option<Vec<(usize, u8, u8)>> {
	match name {
		"Call" => Some(vec![(M_CALL, 0, 0)]),
		"CallE" => Some(vec![(M_CALLE, 0, 0)]),
		"CallM" => Some(vec![(M_CALLM, 0, 0)]),
		"CallT" => Some(vec![(M_CALLT, 0, 0)]),
		_ => None,
	}
}

pub(super) fn micro_post_call_recipe(name: &str) -> Option<Vec<(usize, u8, u8)>> {
	match name {
		"Call" => Some(vec![(M_POST_CALL, 0, 0)]),
		"CallE" => Some(vec![(M_POST_CALLE, 0, 0)]),
		"CallM" => Some(vec![(M_POST_CALLM, 0, 0)]),
		"CallT" => Some(vec![(M_POST_CALLT, 0, 0)]),
		_ => None,
	}
}

pub(super) fn micro_binary_body(expr: &str, fallback: &str, op: &str, meta: &str, lit: &MicroLits) -> String {
	let error = if lit.luau_target {
		format!(
			"local em={}..{}..{} if tu==tw then ERR(em..tu,0) else ERR(em..tu..{}..tw,0) end",
			lit.arith_open, op, lit.arith_on, lit.arith_and
		)
	} else {
		format!(
			"local bad=tu if TYP(u)=={} then bad=tw end ERR({}..bad..{},0)",
			lit.number, lit.arith_msg, lit.value_msg
		)
	};
	format!(
		"local u,w=T[1],T[2] local ou,ow=u,w local tu,tw=TYP(u),TYP(w) if tu=={string} then u=TONUM(u) end if tw=={string} then w=TONUM(w) end if TYP(u)=={number} and TYP(w)=={number} then T[x]={expr} else local f,h=mget(ou,{meta}) if f==nil and not h then local g,h2=mget(ow,{meta}) f=g h=h2 end if f~=nil then T[x]=f(ou,ow) elseif h then T[x]={fallback} else {error} end end",
		number = lit.number,
		string = lit.string,
		meta = meta,
		fallback = fallback,
		error = error,
	)
}

pub(super) fn micro_compare_body(native: &str, op: &str, meta: &str, swapped: bool, lit: &MicroLits) -> String {
	let call = if swapped { "f(w,u)" } else { "f(u,w)" };
	let error = if lit.luau_target {
		format!(
			"ERR({}..tu..{}..{}..tw,0)",
			lit.compare_msg, lit.compare_space, op
		)
	} else {
		format!("ERR({}..tu..{}..tw,0)", lit.compare_msg, lit.with_msg)
	};
	format!(
		"local u,w=T[1],T[2] local tu,tw=TYP(u),TYP(w) if (tu=={number} and tw=={number}) or (tu=={string} and tw=={string}) then T[x]={native} else local f,h=mget(u,{meta}) if f==nil and not h then local g,h2=mget(w,{meta}) f=g h=h2 end if f~=nil and tu==tw then T[x]=not not {call} elseif h and tu==tw then T[x]={native} else {error} end end",
		number = lit.number,
		string = lit.string,
		meta = meta,
		call = call,
		native = native,
		error = error,
	)
}

pub(super) fn call_slot(logical: usize, family: usize) -> String {
	format!("E[E.cb+{}+{}*E.cs]", family * 256, logical)
}

pub(super) fn frame_slot(logical: usize) -> String {
	format!("E[E.rb+{}*E.cs]", logical)
}

/// Phase 18 P1-1/P1-2: audit-only cache-write / cache-clear reporters.
/// Empty in production builds so the artifact carries no audit channel.
#[cfg(feature = "audit-hooks")]
fn sc_dump_hook() -> &'static str {
	// Opt-in at generation time (OBSUCVIM_STR_CACHE_DUMP, set by
	// string_cache_dump_test.py) so an audit-hooks build still emits
	// byte-identical artifacts to production unless the channel is
	// explicitly requested (prod_audit_gate invariant).
	if crate::audit_gate::audit_enabled("OBSUCVIM_STR_CACHE_DUMP") {
		" if OBSUCVIM_SC_DUMP then OBSUCVIM_SC_DUMP[#OBSUCVIM_SC_DUMP+1]=out end"
	} else {
		""
	}
}
#[cfg(not(feature = "audit-hooks"))]
fn sc_dump_hook() -> &'static str {
	""
}
#[cfg(feature = "audit-hooks")]
fn sc_clr_hook() -> &'static str {
	if crate::audit_gate::audit_enabled("OBSUCVIM_STR_CACHE_DUMP") {
		" if OBSUCVIM_SC_CLR then OBSUCVIM_SC_CLR[#OBSUCVIM_SC_CLR+1]=out end"
	} else {
		""
	}
}
#[cfg(not(feature = "audit-hooks"))]
fn sc_clr_hook() -> &'static str {
	""
}

/// CCPD runtime audit channel (rebased plan 15.2): only audit-hooks
/// builds may inject the `OBSUCVIM_CCPD_AUDIT` reporters, and only
/// when the variable is set at generation time. Production builds
/// compile this to `false`, so artifacts stay byte-identical.
#[cfg(feature = "audit-hooks")]
pub(super) fn ccpd_audit_on() -> bool {
	crate::audit_gate::audit_enabled("OBSUCVIM_CCPD_AUDIT")
}
#[cfg(not(feature = "audit-hooks"))]
pub(super) fn ccpd_audit_on() -> bool {
	false
}

pub(super) fn micro_op_body(index: usize, lit: &MicroLits, nop: &str, ccpd: bool) -> String {
	if index >= M_SUPER_BASE {
		return micro_super_body(index, lit, nop, ccpd);
	}
	match index {
		M_FUSE_LOAD_K => {
			"local q = C[(O[2] - E.ka) % 65536 + 1] V[O[1] + 1] = q".to_string()
		}
		M_FUSE_MOVE => {
			"local q = V[O[2] + 1] V[O[1] + 1] = q".to_string()
		}
		M_FUSE_NEW_TABLE => "local q = {} V[O[1] + 1] = q".to_string(),
		M_FUSE_NOT => "local q = not V[O[2] + 1] V[O[1] + 1] = q".to_string(),
		M_FUSE_GET_UP => {
			"local q = ups[O[2] + 1] local w = q.v[q.i] V[O[1] + 1] = w".to_string()
		}
		M_FUSE_SET_UP => {
			"local q = ups[O[1] + 1] local w = V[O[2] + 1] q.v[q.i] = w".to_string()
		}
		M_FUSE_VARGC => "V[O[1] + 1] = vargc".to_string(),
		M_FUSE_BRANCH_FALSE => {
			if ccpd {
				"local _sp=E.pc-1 if not V[O[1] + 1] then E.pc = O[2] E.edge=E.bt.tk[_sp] else E.edge=E.bt.bf[_sp] end E.echg=1".to_string()
			} else {
				"if not V[O[1] + 1] then E.pc = O[2] end".to_string()
			}
		}
		M_FUSE_BRANCH_TRUE => {
			if ccpd {
				"local _sp=E.pc-1 if V[O[1] + 1] then E.pc = O[2] E.edge=E.bt.tk[_sp] else E.edge=E.bt.bf[_sp] end E.echg=1".to_string()
			} else {
				"if V[O[1] + 1] then E.pc = O[2] end".to_string()
			}
		}
		M_FUSE_VARARG_TABLE => {
			"local q = {} for j = 1, vargc do q[j] = vargs[1 + ((j + E.vd - 1) % vargc)] end V[O[1] + 1] = q".to_string()
		}
		M_READ_V => "T[x] = V[O[y] + 1]".to_string(),
		M_WRITE_V => "V[O[x] + 1] = T[y]".to_string(),
		M_READ_C => "T[x] = C[O[y] + 1]".to_string(),
		// Arch-Harden Task 5: constant read with the block-local
		// accumulator removed (GetGlobal only; SetGlobal/LoadStr keep
		// the plain M_READ_C so their indices stay unbiased).
		M_READ_CK => "T[x] = C[(O[y] - E.ka) % 65536 + 1]".to_string(),
		// V19 R5-b：strseal 镜像——非线性折叠（交叉半积+高位回混）+ 明文级联 _pv。
		// 本 handler 作用域无 FLR——整除用幂二次 (x-(x%D))/D 同式镜面。
		M_LOAD_STR => format!(
			"local kf=O[2] local cached=kf>=32768 if cached then kf=kf-32768 end local clr=kf>=16384 if clr then kf=kf-16384 end local out if cached then local sc=E.sc if sc then out=sc[kf+1] end end if out==nil then local q=C[kf+1] local st=O[3] local step=O[4] local n=#q local _pv=0 out={empty} if n>0 then if n<=64 then local _ob={{}} for i=1,n do st=(st*257+step+i+_pv)%65521 local _x=(st+(st%256)*((st-(st%256))/256))%65521 _x=(_x*257+((_x-(_x%256))/256))%65521 local _v=(BYTE(q,i)-(((_x%256)+(((_x-(_x%256))/256)%256))%256))%256 _ob[i]=_v _pv=_v end out=CHAR(UNP(_ob,1,n)) else local _ot,_on,_ob,_ok={{}},0,{{}},0 for i=1,n do st=(st*257+step+i+_pv)%65521 local _x=(st+(st%256)*((st-(st%256))/256))%65521 _x=(_x*257+((_x-(_x%256))/256))%65521 local _v=(BYTE(q,i)-(((_x%256)+(((_x-(_x%256))/256)%256))%256))%256 _ok=_ok+1 _ob[_ok]=_v _pv=_v if _ok==64 then _on=_on+1 _ot[_on]=CHAR(UNP(_ob,1,64)) _ok=0 end end if _ok>0 then _on=_on+1 _ot[_on]=CHAR(UNP(_ob,1,_ok)) end out=TCAT(_ot) end end if cached then if E.sc==nil then E.sc={{}} end E.sc[kf+1]=out{dump} end end T[x]=out if clr and E.sc then E.sc[kf+1]=nil{clr_dump} end",
			dump = sc_dump_hook(),
			clr_dump = sc_clr_hook(),
			empty = lit.empty,
		),
		M_NOT => "T[x] = not T[y]".to_string(),
		M_NEW_TABLE => "T[x] = {}".to_string(),
		M_GET_GLOBAL => "T[x] = G[T[y]]".to_string(),
		M_SET_GLOBAL => "G[T[x]] = T[y]".to_string(),
		M_READ_UP => "T[x] = ups[O[y] + 1]".to_string(),
		M_CELL_GET => "local q = T[y]; T[x] = q.v[q.i]".to_string(),
		M_CELL_SET => "local q = T[x]; q.v[q.i] = T[y]".to_string(),
		M_VARGC => "T[x] = vargc".to_string(),
		M_SET_PC => {
			if ccpd {
				"local _sp=E.pc-1 E.pc = O[x] E.edge=E.bt.jm[_sp] E.echg=1".to_string()
			} else {
				"E.pc = O[x]".to_string()
			}
		}
		M_BRANCH_FALSE => {
			if ccpd {
				"local _sp=E.pc-1 if not T[x] then E.pc = O[y] E.edge=E.bt.tk[_sp] else E.edge=E.bt.bf[_sp] end E.echg=1".to_string()
			} else {
				"if not T[x] then E.pc = O[y] end".to_string()
			}
		}
		M_BRANCH_TRUE => {
			if ccpd {
				"local _sp=E.pc-1 if T[x] then E.pc = O[y] E.edge=E.bt.tk[_sp] else E.edge=E.bt.bf[_sp] end E.echg=1".to_string()
			} else {
				"if T[x] then E.pc = O[y] end".to_string()
			}
		}
		M_ADD => micro_binary_body("u+w", "ou+ow", &lit.add_op, &lit.add, lit),
		M_SUB => micro_binary_body("u-w", "ou-ow", &lit.sub_op, &lit.sub, lit),
		M_MUL => micro_binary_body("u*w", "ou*ow", &lit.mul_op, &lit.mul, lit),
		M_DIV => micro_binary_body("u/w", "ou/ow", &lit.div_op, &lit.div, lit),
		M_MOD => micro_binary_body("u%w", "ou%ow", &lit.mod_op, &lit.mod_, lit),
		M_POW => micro_binary_body("u^w", "ou^ow", &lit.pow_op, &lit.pow, lit),
		M_IDIV => micro_binary_body("FLOOR(u/w)", &lit.idiv_fallback, &lit.idiv_op, &lit.idiv, lit),
		M_UNM => {
			let error = if lit.luau_target {
				format!("ERR({}..tu,0)", lit.unm_msg)
			} else {
				format!("ERR({}..tu..{},0)", lit.arith_msg, lit.value_msg)
			};
			format!(
				"local u=T[y] local ou=u local tu=TYP(u) if tu=={string} then u=TONUM(u) end if TYP(u)=={number} then T[x]=-u else local f,hidden=mget(ou,{meta}) if f~=nil then T[x]=f(ou) elseif hidden then T[x]=-ou else {error} end end",
				number = lit.number, string = lit.string, meta = lit.unm, error = error,
			)
		},
		M_LEN => format!(
			"local u=T[y] local f=HAS_LEN_META and mget(u,{meta}) if f then T[x]=f(u) else T[x]=#u end",
			meta = lit.len,
		),
		M_CONCAT => format!(
			"local u,w=T[1],T[2] local tu,tw=TYP(u),TYP(w) if (tu=={number} or tu=={string}) and (tw=={number} or tw=={string}) then T[x]=u..w else local f,h=mget(u,{meta}) if f==nil and not h then local g,h2=mget(w,{meta}) f=g h=h2 end if f~=nil then T[x]=f(u,w) elseif h then T[x]=u..w else ERR({msg}..tu..{with_msg}..tw,0) end end",
			number = lit.number, string = lit.string, meta = lit.concat,
			msg = lit.concat_msg, with_msg = lit.with_msg,
		),
		M_LT => micro_compare_body("u<w", &lit.lt_op, &lit.lt, false, lit),
		M_LE => micro_compare_body("u<=w", &lit.le_op, &lit.le, false, lit),
		M_GT => micro_compare_body("u>w", &lit.gt_op, &lit.lt, true, lit),
		M_GE => micro_compare_body("u>=w", &lit.ge_op, &lit.le, true, lit),
		M_EQ | M_NE => {
			let result = if index == M_NE { "not eqv" } else { "eqv" };
			format!(
				"local u,w=T[1],T[2] local tu,tw=TYP(u),TYP(w) local eqv if tu==tw and (tu=={number} or tu=={string} or tu=={boolean} or tu=={nil_}) then eqv=u==w elseif tu==tw then local f=mget(u,{meta}) if f~=nil and f==mget(w,{meta}) then eqv=not not f(u,w) else eqv=u==w end else eqv=false end T[x]={result}",
				number = lit.number, string = lit.string, boolean = lit.boolean,
				nil_ = lit.nil, meta = lit.eq,
			)
		}
		M_LOAD_NIL_RANGE => "for j=1,O[y] do V[S[O[x]+j]]=nil end".to_string(),
		M_TABN => "T[2]=T[2]+1 T[1][T[2]]=T[3]".to_string(),
		M_VARG_TABLE => "local q={} for j=1,vargc do q[j]=vargs[1+((j+E.vd-1)%vargc)] end T[x]=q".to_string(),
		M_VARG_TABN => "for j=1,vargc do T[1][T[2]+j]=vargs[1+((j+E.vd-1)%vargc)] end T[2]=T[2]+vargc".to_string(),
		M_CLOSURE => {
			if ccpd {
				let audit = if ccpd_audit_on() {
					" if OBSUCVIM_CCPD_AUDIT then OBSUCVIM_CCPD_AUDIT[#OBSUCVIM_CCPD_AUDIT + 1] = \"C \" .. _sp .. \" \" .. _co .. \" \" .. O[y] end"
				} else {
					""
				};
				format!("local _sp=E.pc-1 local _co=(E.cc[_sp] or 0)+1 E.cc[_sp]=_co{audit} V[O[x]+1]=makefn(E.bt[O[y]],V,ups,S,E.corg(E,_sp,_co,O[y]))")
			} else {
				"V[O[x]+1]=makefn(E.bt[O[y]],V,ups,S)".to_string()
			}
		}
		M_GET_TABLE => format!(
			"local o,j=T[1],T[2] local r if TYP(o)=={string} then r=o[j] elseif TYP(o)=={table_} then r=RGET(o,j) if r==nil then local f,hidden=mget(o,{index}) if TYP(f)=={function} then r=f(o,j) elseif f~=nil then r=f[j] elseif hidden then r=o[j] end end else local f,hidden=mget(o,{index}) if TYP(f)=={function} then r=f(o,j) elseif f~=nil then r=f[j] elseif hidden then r=o[j] else ERR({msg}..TYP(o)..{index_with}..TSTR(j)..{index_quote},0) end end T[x]=r",
			table_ = lit.table_, string = lit.string, index = lit.index, function = lit.function,
			msg = lit.index_msg, index_with = lit.index_with_msg, index_quote = lit.index_quote,
		),
		M_SET_TABLE => format!(
			"local o,j,w=T[1],T[2],T[3] if TYP(o)~={table_} then local f,hidden=mget(o,{newindex}) if TYP(f)=={function} then f(o,j,w) elseif f~=nil then f[j]=w elseif hidden then o[j]=w else ERR({msg}..TYP(o)..{index_with}..TSTR(j)..{index_quote},0) end else if RGET(o,j)==nil then local f,hidden=mget(o,{newindex}) if TYP(f)=={function} then f(o,j,w) elseif f~=nil then f[j]=w elseif hidden then o[j]=w else RSET(o,j,w) end else RSET(o,j,w) end end",
			table_ = lit.table_, newindex = lit.newindex, function = lit.function,
			msg = lit.index_msg, index_with = lit.index_with_msg, index_quote = lit.index_quote,
		),
		// Phase 18 P1-3: distributed runtime string-cache canary. `PD()` is the
		// guard's bounded fail-closed abort (guard builds only).
		M_CANARY => format!(
			"do local c=O[1] local ok=(c==0 and RAWEQ(CHAR(65),{lit_a}) and TYP(STBL[{char_}])=={function})or(c==1 and RAWEQ(#({lit_abc}),3) and TYP(STBL[{char_}])=={function})or(c==2 and TYP(STBL)=={table_} and TYP(STBL[{char_}])=={function})or(c==3 and RAWEQ(CHAR(BYTE({lit_z})),{lit_z}) and TYP(STBL[{char_}])=={function}) E.ka=(E.ka+(ok and {ka_ok} or {ka_fail}))%65536 if not ok then PD() end end",
			ka_ok = isa::KA_DELTA_CANARY_OK,
			ka_fail = isa::KA_DELTA_CANARY_FAIL,
			lit_a = lit.canary_a,
			lit_abc = lit.canary_abc,
			lit_z = lit.canary_z,
			char_ = lit.canary_char,
			table_ = lit.table_,
			function = lit.function,
		),
		// Mod 4: CCPD's bdec installs a per-variant step in `E.kst`;
		// the classic decoder leaves it nil and keeps the uniform
		// KA_DELTA_NOP step (mirrors `isa::KA_NOP_STEPS`).
		M_NOP => format!("{nop} E.ka=(E.ka+(E.kst or {}))%65536", isa::KA_DELTA_NOP),
		M_MKSTR => format!(
			"local ms=({mk1}*O[1]+{mk2})%65536 local q1=(O[2]-ms)%65536 local q2=(O[3]-ms)%65536 local q3=(O[4]-ms)%65536 local n=FLOOR(q3/256) local q={{q1%256,FLOOR(q1/256),q2%256,FLOOR(q2/256),q3%256}} V[O[1]+1]=(n>0) and CHAR(UNP(q,1,n)) or {empty}",
			mk1 = lit.mk1, mk2 = lit.mk2, empty = lit.empty,
		),
		M_RETURN => {
			let lb = frame_slot(0);
			let ln = frame_slot(1);
			let out_slot = frame_slot(2);
			let total_slot = frame_slot(3);
			format!("local out={{}} local n=O[2] local total if n==255 then local pre=O[4] for j=1,pre do out[j]=V[S[O[1]+j]] end if O[3]==1 then for j=1,vargc do out[pre+j]=vargs[1+((j+E.vd-1)%vargc)] end total=pre+vargc else for j=1,{ln} do local s=S[{lb}+j] if s then out[pre+j]=V[s] else out[pre+j]=X[{lb}+j] end end total=pre+{ln} end else for j=1,n do out[j]=V[S[O[1]+j]] end total=n end {out_slot}=out {total_slot}=total E.done=(E.vd+E.cs)%65521", lb=lb, ln=ln, out_slot=out_slot, total_slot=total_slot)
		}
		M_CALL => {
			let z: Vec<String> = (0..7).map(|i| call_slot(i, 1)).collect();
			format!("local bs=O[1]+1 local f=V[S[bs]] local fn,selfv=resolve_call(f) local off=selfv and 1 or 0 local nargs=O[2]+off local av={{}} if off==1 then av[1]=f end for j=1,O[2] do av[off+j]=V[S[bs+j]] end if O[4]==1 then for j=1,vargc do av[nargs+j]=vargs[1+((j+E.vd-1)%vargc)] end nargs=nargs+vargc end {f}=fn {a}=av {n}=nargs {oa}=O[1] {ob}=O[2] {oc}=O[3] {od}=O[4] E.callx=(E.vd+1)%17", f=z[0], a=z[1], n=z[2], oa=z[3], ob=z[4], oc=z[5], od=z[6])
		}
		M_CALLE => {
			let z: Vec<String> = (0..7).map(|i| call_slot(i, 2)).collect();
			format!("local bs=O[1]+1 local f=V[S[bs]] local fn,selfv=resolve_call(f) local off=selfv and 1 or 0 local nf=O[2] local va=O[4]%2==1 local tail=O[4]>=2 local nargs=nf+off if tail then nargs=nargs+V[S[bs+nf+1]] end local av={{}} if off==1 then av[1]=f end local lim=tail and (nf+V[S[bs+nf+1]]) or nf for j=1,lim do if tail and j>nf then local z=bs+j+1 local s=S[z] if s then av[off+j]=V[s] else av[off+j]=X[z] end else av[off+j]=V[S[bs+j]] end end if va then for j=1,vargc do av[nargs+j]=vargs[1+((j+E.vd-1)%vargc)] end nargs=nargs+vargc end {f}=fn {a}=av {n}=nargs {oa}=O[1] {ob}=O[2] {oc}=O[3] {od}=O[4] E.callx=(E.vd+2)%17", f=z[0], a=z[1], n=z[2], oa=z[3], ob=z[4], oc=z[5], od=z[6])
		}
		M_CALLM => {
			let z: Vec<String> = (0..7).map(|i| call_slot(i, 3)).collect();
			format!("local bs=O[1]+1 local f=V[S[bs]] local fn,selfv=resolve_call(f) local off=selfv and 1 or 0 local nf=O[2] local nt=V[S[bs+nf+1]] local nargs=nf+nt+off local av={{}} if off==1 then av[1]=f end for j=1,nf+nt do if j<=nf then av[off+j]=V[S[bs+j]] else local z=bs+j+1 local s=S[z] if s then av[off+j]=V[s] else av[off+j]=X[z] end end end if O[4]==1 then for j=1,vargc do av[nargs+j]=vargs[1+((j+E.vd-1)%vargc)] end nargs=nargs+vargc end {f}=fn {a}=av {n}=nargs {oa}=O[1] {ob}=O[2] {oc}=O[3] {od}=O[4] E.callx=(E.vd+3)%17", f=z[0], a=z[1], n=z[2], oa=z[3], ob=z[4], oc=z[5], od=z[6])
		}
		M_CALLT => {
			let z: Vec<String> = (0..9).map(|i| call_slot(i, 4)).collect();
			format!("local f=V[S[O[1]+1]] local fn,selfv=resolve_call(f) local off=selfv and 1 or 0 local nf=FLOOR(O[4]/4) local va=FLOOR(O[4]/2)%2==1 local tail=O[4]%2==1 local nt=tail and V[S[O[1]+nf+2]] or 0 local nargs=nf+off+nt local av={{}} if off==1 then av[1]=f end for j=1,nf+nt do if tail and j>nf then local z=O[1]+j+2 local s=S[z] if s then av[off+j]=V[s] else av[off+j]=X[z] end else av[off+j]=V[S[O[1]+j+1]] end end if va then for j=1,vargc do av[nargs+j]=vargs[1+((j+E.vd-1)%vargc)] end nargs=nargs+vargc end {f}=fn {a}=av {n}=nargs {oa}=O[1] {ob}=O[2] {oc}=O[3] {od}=O[4] {tt}=V[O[2]+1] {tn}=V[O[3]+1] E.callx=(E.vd+4)%17", f=z[0], a=z[1], n=z[2], oa=z[3], ob=z[4], oc=z[5], od=z[6], tt=z[7], tn=z[8])
		}
		M_POST_CALL | M_POST_CALLM => {
			let lb = frame_slot(0);
			let ln = frame_slot(1);
			format!("local bs=O[1]+1 {lb}=bs {ln}=N local wn=N if O[3]~=255 then wn=O[3] end for j=1,wn do local s=S[bs+j] if s then V[s]=R[j] else X[bs+j]=R[j] end end", lb=lb, ln=ln)
		}
		M_POST_CALLE => "local bs=O[1]+1 for j=1,N do local s=S[bs+j] if s then V[s]=R[j] else X[bs+j]=R[j] end end V[S[bs]]=N".to_string(),
		M_POST_CALLT => {
			let q = call_slot(7, 4);
			let n = call_slot(8, 4);
			format!("local q={q} local n={n} for j=1,N do q[n+j]=R[j] end V[O[3]+1]=n+N", q=q, n=n)
		}
		// invariant: `index` is a static micro-op code below M_SUPER_BASE (the caller routes index >= M_SUPER_BASE to micro_super_body) and the arms above cover every M_* code in that static range
		_ => unreachable!(),
	}
}

pub(super) fn micro_super_body(index: usize, lit: &MicroLits, nop: &str, ccpd: bool) -> String {
	// invariant: the only caller (micro_op_body) enters here with index >= M_SUPER_BASE
	let slot = index
		.checked_sub(M_SUPER_BASE)
		.expect("superoperator index below base");
	// invariant: index < M_COUNT = M_SUPER_BASE + MICRO_SUPER_NAMES.len(), both compile-time constants, so slot is inside the static name list
	let name = *MICRO_SUPER_NAMES
		.get(slot)
		.expect("superoperator index out of range");
	// invariant: every MICRO_SUPER_NAMES entry has a primitive recipe in the static table (pinned by the template tests)
	let primitive = micro_primitive_recipe(name).expect("superoperator recipe missing");
	let mut body = String::new();
	for (kind, x, y) in primitive {
		let step = micro_op_body(kind, lit, nop, ccpd);
		body.push_str(&format!("do local x={x} local y={y} {step} end "));
	}
	body
}

#[cfg(test)]
mod micro_fusion_tests {
	use super::*;

	fn is_fused(kind: usize) -> bool {
		(kind >= M_SUPER_BASE && kind < M_COUNT)
			|| matches!(
				kind,
				M_FUSE_LOAD_K
					| M_FUSE_MOVE
					| M_FUSE_NEW_TABLE
					| M_FUSE_NOT
					| M_FUSE_GET_UP
					| M_FUSE_SET_UP
					| M_FUSE_VARGC
					| M_FUSE_BRANCH_FALSE
					| M_FUSE_BRANCH_TRUE
					| M_FUSE_VARARG_TABLE
			)
	}

	#[test]
	fn safe_internal_sequences_emit_one_superoperator() {
		let cases = [
			("LoadK", M_FUSE_LOAD_K),
			("Move", M_FUSE_MOVE),
			("NewTab", M_FUSE_NEW_TABLE),
			("Not", M_FUSE_NOT),
			("GetUp", M_FUSE_GET_UP),
			("SetUp", M_FUSE_SET_UP),
			("VarArgC", M_FUSE_VARGC),
			("Jf", M_FUSE_BRANCH_FALSE),
			("Jt", M_FUSE_BRANCH_TRUE),
			("VarArgTab", M_FUSE_VARARG_TABLE),
		];
		for (name, expected_kind) in cases {
			assert_eq!(
				micro_recipe(name).unwrap(),
				vec![(expected_kind, 0, 0)],
				"{name} should decode as one fused record"
			);
		}
	}

	#[test]
	fn multi_primitive_superoperators_expand_in_original_order() {
		let mut pool = StrPool::new(false);
		let lit = MicroLits::new(&mut pool, (17, 31), false, false);
		for (slot, name) in MICRO_SUPER_NAMES.iter().enumerate() {
			let recipe = micro_recipe(name).unwrap();
			assert_eq!(recipe, vec![(M_SUPER_BASE + slot, 0, 0)], "{name}");
			assert!(is_fused(recipe[0].0));
			let primitive = micro_primitive_recipe(name).unwrap();
			assert!(primitive.len() > 1, "{name} should represent a multi-step recipe");
			let body = micro_op_body(recipe[0].0, &lit, "", false);
			let mut after = 0;
			for (kind, x, y) in primitive {
				let inner = micro_op_body(kind, &lit, "", false);
				let needle = format!("do local x={x} local y={y} {inner} end ");
				let offset = body[after..]
					.find(&needle)
					.unwrap_or_else(|| panic!("{name} superoperator lost/reordered {inner}"));
				after += offset + needle.len();
			}
		}
	}

	#[test]
	fn every_multi_step_isa_recipe_has_one_superoperator() {
		for name in OP_NAMES {
			if let Some(primitive) = micro_primitive_recipe(name) {
				if primitive.len() > 1 {
					assert!(MICRO_SUPER_NAMES.contains(&name), "{name} lacks a superoperator");
					assert_eq!(micro_recipe(name).unwrap().len(), 1, "{name}");
				}
			}
		}
	}

	#[test]
	fn call_and_return_boundaries_remain_separate_phases() {
		for name in ["Call", "CallE", "CallM", "CallT"] {
			assert_eq!(micro_call_recipe(name).unwrap().len(), 1, "{name}");
			assert_eq!(micro_post_call_recipe(name).unwrap().len(), 1, "{name} post-call");
		}
		assert_eq!(micro_recipe("Return").unwrap(), vec![(M_RETURN, 0, 0)]);
	}

	#[test]
	fn core_string_primitives_bypass_replaceable_library_table() {
		assert_eq!(VmPrim::StrByte.lua_bind_expr(), "(\"\")[\"byte\"]");
		assert_eq!(VmPrim::StrSub.lua_bind_expr(), "(\"\")[\"sub\"]");
		assert_eq!(VmPrim::StrChar.lua_bind_expr(), "(\"\")[\"char\"]");
	}

	#[test]
	fn fused_bodies_do_not_use_shard_scratch_temporaries() {
		let mut pool = StrPool::new(false);
		let lit = MicroLits::new(&mut pool, (17, 31), false, false);
		for kind in [
			M_FUSE_LOAD_K,
			M_FUSE_MOVE,
			M_FUSE_NEW_TABLE,
			M_FUSE_NOT,
			M_FUSE_GET_UP,
			M_FUSE_SET_UP,
			M_FUSE_VARGC,
			M_FUSE_BRANCH_FALSE,
			M_FUSE_BRANCH_TRUE,
			M_FUSE_VARARG_TABLE,
		] {
			let body = micro_op_body(kind, &lit, "", false);
			assert!(body.contains("V["), "fused body {kind} lost its destination");
			assert!(!body.contains("T["), "fused body {kind} uses shard scratch state");
		}
	}
}

// R073 体积：n 份 _mx 微解释器逐字节同源（codes/field_perm/carrier 均为参数），
// 工厂化 = 1 份共享函数体 _MXF + 每 shard 一个薄包装闭包。md 滚动方言不变
// （每 shard 仍注册全 kind 集），运行期语义与逐份展开逐字节等价。
// V19 R6-a：工厂形态多态——名随机构、签名尾挂 0..=3 个死参（签名计数
// 每篇产物在 15..=18 间抖动，「参数数==15 的唯一函数」正则锚点灭绝；
// 另有形态等价副本 decoy 分流命中数，见发射点）。死参永不参与语义。
pub(super) fn micro_rank_tree(items: &[(usize, String)], rev: bool) -> String {
	if items.is_empty() {
		return String::new();
	}
	if items.len() == 1 {
		return items[0].1.clone();
	}
	let mid = items.len() / 2;
	let pivot_rank = items[mid - 1].0;
	if rev {
		format!(
			"if rk > {} then {} else {} end",
			pivot_rank,
			micro_rank_tree(&items[mid..], false),
			micro_rank_tree(&items[..mid], true)
		)
	} else {
		format!(
			"if rk <= {} then {} else {} end",
			pivot_rank,
			micro_rank_tree(&items[..mid], true),
			micro_rank_tree(&items[mid..], false)
		)
	}
}

pub(super) fn micro_rank_ternary(items: &[(usize, String)]) -> String {
	if items.len() <= 2 {
		return micro_rank_tree(items, false);
	}
	let n = items.len();
	let a = n / 3;
	let b = (2 * n) / 3;
	let r1 = items[a - 1].0;
	let r2 = items[b - 1].0;
	format!(
		"if rk <= {} then {} elseif rk <= {} then {} else {} end",
		r1,
		micro_rank_ternary(&items[..a]),
		r2,
		micro_rank_ternary(&items[a..b]),
		micro_rank_ternary(&items[b..])
	)
}

pub(super) fn micro_factory_source(
	kinds: &[usize],
	variant: u8,
	lit: &MicroLits,
	nop: &str,
	rng: &mut Rng,
	fname: &str,
	dead_params: &[&str],
	ccpd: bool,
) -> (String, Vec<usize>) {
	let mut items: Vec<(usize, String)> = kinds
		.iter()
		.map(|&i| (i, micro_op_body(i, lit, nop, ccpd)))
		.collect();
	rng.shuffle(&mut items);
	let order: Vec<usize> = items.iter().map(|x| x.0).collect();
	let ranked: Vec<(usize, String)> = items
		.into_iter()
		.enumerate()
		.map(|(idx, (_, body))| (idx + 1, body))
		.collect();
	let dispatch = if ranked.is_empty() {
		String::new()
	} else {
		let tree = match variant % 4 {
			0 => micro_rank_tree(&ranked, false),
			1 => {
				let evens: Vec<(usize, String)> =
					ranked.iter().filter(|(r, _)| r % 2 == 0).cloned().collect();
				let odds: Vec<(usize, String)> =
					ranked.iter().filter(|(r, _)| r % 2 == 1).cloned().collect();
				if evens.is_empty() || odds.is_empty() {
					micro_rank_tree(&ranked, false)
				} else {
					format!(
						"if rk % 2 == 0 then {} else {} end",
						micro_rank_tree(&evens, false),
						micro_rank_tree(&odds, true)
					)
				}
			}
			2 => micro_rank_ternary(&ranked),
			_ => micro_rank_tree(&ranked, true),
		};
		format!("local rk = zC[op] if rk then {} end", tree)
	};
	let mut extra = String::new();
	for dp in dead_params {
		extra.push(',');
		extra.push_str(dp);
	}
	// Arch-Harden Task 3：微载体第二层掩码由线性 (zM + p*zS) 改为 65521 域
	// 非线性折叠 zf(p)（种子含 MZD），与载体构建侧 _mf 同式；编码时 shell 的
	// MZD 恒为初值 0（MZD=(_mc-…) 在 micro_fill 末尾才赋值），工厂解码时为
	// 终值——干净环境两端同为 0，载体/环境校验失配则解码整体漂移 fail-closed。
	let step_body = format!(
		"local d1=(BYTE(zB,_ip)-zf(_ip))%256 local d2=(BYTE(zB,_ip+1)-zf(_ip+1))%256 local d3=(BYTE(zB,_ip+2)-zf(_ip+2))%256 DK[1],DK[2],DK[3]=d1,d2,d3 local op,x,y=DK[z1],DK[z2],DK[z3] {dispatch}",
		dispatch = dispatch
	);
	let loop_src = match (variant / 4) % 3 {
		0 => format!(
			"local _ip=ip while _ip<=pe do {step} _ip=_ip+3 end",
			step = step_body
		),
		1 => format!("for _ip=ip,pe,3 do {step} end", step = step_body),
		_ => format!(
			"if ip<=pe then local _ip=ip repeat {step} _ip=_ip+3 until _ip>pe end",
			step = step_body
		),
	};
	let src = format!(
		"local function {fname}(E,a,b,c,d,o,R,N,zB,zM,zS,zC,z1,z2,z3{extra}) local V,C,S,X,G,vargs,vargc,ups,makefn,mget,resolve_call,HAS_LEN_META,FLOOR,ERR,TYP,GMT,RGET,RSET=E[1],E[2],E[3],E[4],E[5],E[6],E[7],E[8],E[9],E[10],E[11],E[13],E[15],E[16],E[17],E[18],E[19],E[20] local vd=E.vd vargc=(vargc-vd)%65536 local O={{a,b,c,d}} local T={{}} local DK={{}} local zf=function(p) local s=(zM+p*zS+MZD)%65521 s=(s+(s%256)*FLOOR(s/256))%65521 return (s*257+FLOOR(s/256))%65521%256 end local n=(BYTE(zB,o)-zf(o))%256 local ip=o+1 local pe=ip+n-1 {loop_src} DK[1],DK[2],DK[3]=nil,nil,nil for _ti=1,3 do T[_ti]=nil end for _oi=1,4 do O[_oi]=nil end end ",
		fname = fname,
		extra = extra,
		loop_src = loop_src,
	);
	(src, order)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn micro_shard_wrapper(
	index: usize,
	shard: &MicroShard,
	order: &[usize],
	fname: &str,
	wname: &str,
	snames: &(String, String, String),
	dead_args: &[String],
) -> String {
	let mut logical_pos = [0usize; 3];
	for (physical, logical) in shard.field_perm.iter().enumerate() {
		logical_pos[*logical] = physical + 1;
	}
	let map_entries = order
		.iter()
		.enumerate()
		.map(|(rank, &k)| format!("[{}]={}", shard.codes[k], rank + 1))
		.collect::<Vec<_>>()
		.join(",");
	let zc_name = format!("_zc{}_{}", index, shard.codes[0]);
	let mut x = String::new();
	for da in dead_args {
		x.push(',');
		x.push_str(da);
	}
	format!(
		"local {zc}={{{map_entries}}} local {w}=function(E,a,b,c,d,o,R,N) return {f}(E,a,b,c,d,o,R,N,{mb},{ms},{mt},{zc},{p1},{p2},{p3}{x}) end ",
		zc = zc_name,
		map_entries = map_entries,
		w = wname,
		f = fname,
		mb = snames.0,
		ms = snames.1,
		mt = snames.2,
		p1 = logical_pos[0],
		p2 = logical_pos[1],
		p3 = logical_pos[2],
		x = x,
	)
}

/// Rust mirror of the runtime `zf` fold (65521-domain, nonlinear):
/// `s = seed % 65521; s = (s + (s % 256) * floor(s / 256)) % 65521;
/// return (s * 257 + floor(s / 256)) % 65521 % 256`. Used by the
/// Mod 1 micro-carrier environment mask; the shell replays the same
/// three steps in Lua (all intermediates are exact in f64).
pub(super) fn zf_fold_65521(seed: u64) -> u8 {
	let mut s = seed % 65_521;
	s = (s + (s % 256) * (s / 256)) % 65_521;
	((s * 257 + s / 256) % 65_521 % 256) as u8
}

