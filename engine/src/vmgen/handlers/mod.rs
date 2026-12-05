
use crate::vmgen::strpool::StrPool;

pub mod call;
pub mod calle;
pub mod callm;
pub mod callt;
pub mod closure;
pub mod concat;
pub mod eq;
pub mod gettab;
pub mod idiv;
pub mod len;
pub mod loadnil;
pub mod loadstr;
pub mod canary;
mod mkstr;
pub mod ne;
pub mod nop;
pub mod ret;
pub mod settab;
pub mod tabn;
pub mod unm;
pub mod vargtab;

pub fn n_formats(name: &str, v15: bool) -> u8 {
	match name {
		"Return" if v15 => 1,
		_ => match name {
			"Add" | "Sub" | "Mul" | "Div" | "Mod" | "Pow" => 3,
			"Lt" | "Le" | "Gt" | "Ge" => 3,
			_ => 2,
		},
	}
}

pub fn gen(name: &str, fmt: u8, v15: bool, p: &mut StrPool, mk: (u16, u16), luau_target: bool) -> String {
	match name {
		"Jmp" => if fmt == 0 { "pc = b".to_string() } else { "do pc = b end".to_string() },
		"Jf" => if fmt == 0 { "if not V[a + 1] then pc = b end".to_string() } else { "local t = V[a + 1]; if not t then pc = b end".to_string() },
		"Jt" => if fmt == 0 { "if V[a + 1] then pc = b end".to_string() } else { "local t = V[a + 1]; if t then pc = b end".to_string() },
		"LoadNil" => {
			if v15 {
				loadnil::code_v15(fmt)
			} else {
				loadnil::code(fmt)
			}
		}
		"LoadK" => if fmt == 0 { "V[a + 1] = C[b + 1]".to_string() } else { "local t = C[b + 1]; V[a + 1] = t".to_string() },
		"LoadStr" => loadstr::code(fmt),
		"Move" => if fmt == 0 { "V[a + 1] = V[b + 1]".to_string() } else { "local t = V[b + 1]; V[a + 1] = t".to_string() },
		"Add" => bin_op_body(fmt, "__add", &|x, y| format!("{x} + {y}"), p, luau_target),
		"Sub" => bin_op_body(fmt, "__sub", &|x, y| format!("{x} - {y}"), p, luau_target),
		"Mul" => bin_op_body(fmt, "__mul", &|x, y| format!("{x} * {y}"), p, luau_target),
		"Div" => bin_op_body(fmt, "__div", &|x, y| format!("{x} / {y}"), p, luau_target),
		"Mod" => bin_op_body(fmt, "__mod", &|x, y| format!("{x} % {y}"), p, luau_target),
		"Pow" => bin_op_body(fmt, "__pow", &|x, y| format!("{x} ^ {y}"), p, luau_target),
		"Concat" => concat::code(fmt, p),
		"Unm" => unm::code(fmt, p, luau_target),
		"Not" => if fmt == 0 { "V[a + 1] = not V[b + 1]".to_string() } else { "local t = V[b + 1]; V[a + 1] = not t".to_string() },
		"Len" => len::code(fmt, p),
		"Lt" => cmp_body(fmt, "x < y", "__lt", false, p, luau_target),
		"Le" => cmp_body(fmt, "x <= y", "__le", false, p, luau_target),
		"Gt" => cmp_body(fmt, "x > y", "__lt", true, p, luau_target),
		"Ge" => cmp_body(fmt, "x >= y", "__le", true, p, luau_target),
		"Eq" => eq::code(fmt, p),
		"Ne" => ne::code(fmt, p),
		"Idiv" => idiv::code(fmt, p, luau_target),
		"NewTab" => if fmt == 0 { "V[a + 1] = {}".to_string() } else { "local t = {}; V[a + 1] = t".to_string() },
		"GetTab" => gettab::code(fmt, p),
		"SetTab" => settab::code(fmt, p),
		"TabN" => tabn::code(fmt),
		"CallT" => {
			if v15 {
				callt::code_v15(fmt)
			} else {
				callt::code(fmt)
			}
		}
		"Closure" => {
			if v15 {
				closure::code_v15(fmt)
			} else {
				closure::code(fmt)
			}
		}
		"Call" => {
			if v15 {
				call::code_v15(fmt)
			} else {
				call::code(fmt)
			}
		}
		"VarArgTab" => vargtab::code(fmt),
		"VarArgC" => if fmt == 0 { "V[a + 1] = vargc".to_string() } else { "local n = vargc; V[a + 1] = n".to_string() },
		"VarArgTabN" => if fmt == 0 { "local t = V[a + 1]; local n = V[b + 1]; for i = 1, vargc do t[n + i] = vargs[i] end; V[b + 1] = n + vargc".to_string() } else { "local t = V[a + 1]; local n = V[b + 1]; local i = 1; while i <= vargc do t[n + i] = vargs[i]; i = i + 1 end; V[b + 1] = n + vargc".to_string() },
		"GetGlobal" => if fmt == 0 { "V[a + 1] = G[C[b + 1]]".to_string() } else { "local k = C[b + 1]; V[a + 1] = G[k]".to_string() },
		"SetGlobal" => if fmt == 0 { "G[C[b + 1]] = V[a + 1]".to_string() } else { "local k = C[b + 1]; local val = V[a + 1]; G[k] = val".to_string() },
		"GetUp" => if fmt == 0 { "local u = ups[b + 1]; V[a + 1] = u.v[u.i]".to_string() } else { "local uc = ups[b + 1]; V[a + 1] = uc.v[uc.i]".to_string() },
		"SetUp" => if fmt == 0 { "local u = ups[a + 1]; u.v[u.i] = V[b + 1]".to_string() } else { "local uc = ups[a + 1]; uc.v[uc.i] = V[b + 1]".to_string() },
		"Return" => {
			if v15 {
				ret::code_v15()
			} else {
				ret::code(fmt)
			}
		}
		"CallE" => {
			if v15 {
				calle::code_v15(fmt)
			} else {
				calle::code(fmt)
			}
		}
		"CallM" => {
			if v15 {
				callm::code_v15(fmt)
			} else {
				callm::code(fmt)
			}
		}
		"MkStr" => mkstr::code(fmt, mk),
		"Canary" => canary::code(fmt, p),
		"Nop" => nop::code(fmt),
		// invariant: the opcode name table is static; names come from isa.rs OP_NAMES, not from input
		_ => panic!("unknown opcode name {name}"),
	}
}

pub(crate) fn bin_op_body(
	fmt: u8,
	mm: &str,
	expr: &dyn Fn(&str, &str) -> String,
	p: &mut StrPool,
	luau_target: bool,
) -> String {
	let number = p.lit("number");
	let string = p.lit("string");
	let meta = p.lit(mm);
	let msg = p.lit("attempt to perform arithmetic on a ");
	let value = p.lit(" value");
	let (err_xy, err_uw) = if luau_target {
		let op = match mm {
			"__add" => "add",
			"__sub" => "sub",
			"__mul" => "mul",
			"__div" => "div",
			"__mod" => "mod",
			"__pow" => "pow",
			// invariant: the metamethod table is a static 8-entry list matched exhaustively
			_ => unreachable!("unknown arithmetic metamethod {mm}"),
		};
		let open = p.lit("attempt to perform arithmetic (");
		let op = p.lit(op);
		let on = p.lit(") on ");
		let and = p.lit(" and ");
		let make_error = |left_ty: &str, right_ty: &str| {
			format!(
				"local em={open}..{op}..{on}; if {left_ty}=={right_ty} then ERR(em..{left_ty},0) else ERR(em..{left_ty}..{and}..{right_ty},0) end"
			)
		};
		(make_error("tx", "ty"), make_error("tu", "tw"))
	} else {
		(
			format!("local bad=tx; if TYP(x)=={number} then bad=ty end; ERR({msg}..bad..{value},0)"),
			format!("local bad=tu; if TYP(u)=={number} then bad=tw end; ERR({msg}..bad..{value},0)"),
		)
	};
	match fmt {
		0 => format!(
			"local x=V[b+1]; local y=V[c+1]; local ox,oy=x,y; local tx,ty=TYP(x),TYP(y); if tx=={string} then x=TONUM(x) end; if ty=={string} then y=TONUM(y) end; if TYP(x)=={number} and TYP(y)=={number} then V[a+1]={exy} else local f,h=mget(ox,{meta}); if f==nil and not h then local g,h2=mget(oy,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=f(ox,oy) elseif h then V[a+1]={native} else {err_xy} end end",
			exy = expr("x", "y"),
			native = expr("ox", "oy"),
			err_xy = err_xy,
		),
		1 => format!(
			"local u=V[b+1]; local w=V[c+1]; local ou,ow=u,w; local tu,tw=TYP(u),TYP(w); if tu=={string} then u=TONUM(u) end; if tw=={string} then w=TONUM(w) end; if TYP(u)=={number} and TYP(w)=={number} then V[a+1]={euw} else local f,h=mget(ou,{meta}); if f==nil and not h then local g,h2=mget(ow,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=f(ou,ow) elseif h then V[a+1]={native} else {err_uw} end end",
			euw = expr("u", "w"),
			native = expr("ou", "ow"),
			err_uw = err_uw,
		),
		_ => format!(
			"local x=V[b+1]; local y=V[c+1]; local ox,oy=x,y; local tx,ty=TYP(x),TYP(y); if tx=={string} then x=TONUM(x) end; if ty=={string} then y=TONUM(y) end; if TYP(x)=={number} and TYP(y)=={number} then V[a+1]={exy} else local f,h=mget(ox,{meta}); if f==nil and not h then local g,h2=mget(oy,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=f(ox,oy) elseif h then V[a+1]={native} else {err_xy} end end",
			exy = expr("x", "y"),
			native = expr("ox", "oy"),
			err_xy = err_xy,
		),
	}
}

pub(crate) fn cmp_body(
	fmt: u8,
	native: &str,
	mm: &str,
	swapped: bool,
	p: &mut StrPool,
	luau_target: bool,
) -> String {
	let number = p.lit("number");
	let string = p.lit("string");
	let meta = p.lit(mm);
	let msg = p.lit("attempt to compare ");
	let with = p.lit(" with ");
	// invariant: native is a static comparison-op template string with a fixed two-token shape
	let op = native.split_whitespace().nth(1).expect("comparison operator");
	let op = p.lit(op);
	let space = p.lit(" ");
	let call = |x: &str, y: &str| {
		if swapped {
			format!("f({y}, {x})")
		} else {
			format!("f({x}, {y})")
		}
	};
	let error = |left: &str, right: &str| {
		if luau_target {
			format!("ERR({msg}..TYP({left})..{space}..{op}..{space}..TYP({right}),0)")
		} else {
			format!("ERR({msg}..TYP({left})..{with}..TYP({right}),0)")
		}
	};
	let nat = native;
	match fmt {
		0 => format!(
			"local x=V[b+1]; local y=V[c+1]; if TYP(x)=={number} and TYP(y)=={number} then V[a+1]={nat} elseif TYP(x)=={string} and TYP(y)=={string} then V[a+1]={nat} else local f,h=mget(x,{meta}); if f==nil and not h then local g,h2=mget(y,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=not not {cxy} elseif h then V[a+1]={nat} else {err_xy} end end",
			cxy = call("x", "y"),
			err_xy = error("x", "y"),
		),
		1 => {
			let nat_uw = native.replace('x', "u").replace('y', "w");
			format!(
				"local u=V[b+1]; local w=V[c+1]; if TYP(u)=={number} and TYP(w)=={number} then V[a+1]={nat_uw} elseif TYP(u)=={string} and TYP(w)=={string} then V[a+1]={nat_uw} else local f,h=mget(u,{meta}); if f==nil and not h then local g,h2=mget(w,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=not not {cuw} elseif h then V[a+1]={nat_uw} else {err_uw} end end",
				cuw = call("u", "w"),
				err_uw = error("u", "w"),
			)
		}
		_ => format!(
			"local x=V[b+1]; local y=V[c+1]; local tx=TYP(x); local ty=TYP(y); if tx=={number} and ty=={number} then V[a+1]={nat} elseif tx=={string} and ty=={string} then V[a+1]={nat} else local f,h=mget(x,{meta}); if f==nil and not h then local g,h2=mget(y,{meta}); f=g; h=h2 end; if f~=nil then V[a+1]=not not {cxy} elseif h then V[a+1]={nat} else {err_xy_typed} end end",
			cxy = call("x", "y"),
			err_xy_typed = if luau_target {
				format!("ERR({msg}..tx..{space}..{op}..{space}..ty,0)")
			} else {
				format!("ERR({msg}..tx..{with}..ty,0)")
			},
		),
	}
}
