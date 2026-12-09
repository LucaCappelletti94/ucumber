// auto-generated: "lalrpop 0.23.2"
// sha3: 22c36593dc38f2fa150e5febdd59ba2c9130aea11a70a567c369a7aff9a5df6c
// features: 
use lalrpop_util::ParseError;
use crate::grammar::{Exponent, Semantics, Sign};
#[allow(unused_extern_crates)]
extern crate lalrpop_util as __lalrpop_util;
#[allow(unused_imports)]
use self::__lalrpop_util::state_machine as __state_machine;
#[allow(unused_extern_crates)]
extern crate alloc;

#[rustfmt::skip]
#[allow(explicit_outlives_requirements, non_snake_case, non_camel_case_types, unused_mut, unused_variables, unused_imports, unused_parens, clippy::needless_lifetimes, clippy::type_complexity, clippy::needless_return, clippy::too_many_arguments, clippy::match_single_binding, clippy::clone_on_copy, clippy::unit_arg)]
mod __parse__Unit {

    use lalrpop_util::ParseError;
    use crate::grammar::{Exponent, Semantics, Sign};
    #[allow(unused_extern_crates)]
    extern crate lalrpop_util as __lalrpop_util;
    #[allow(unused_imports)]
    use self::__lalrpop_util::state_machine as __state_machine;
    #[allow(unused_extern_crates)]
    extern crate alloc;
    use self::__lalrpop_util::lexer::Token;
    #[allow(dead_code)]
    pub(crate) enum __Symbol<'input, S>
     where S: Semantics
     {
        Variant0(&'input str),
        Variant1(Option<&'input str>),
        Variant2(S::Value),
        Variant3(Exponent<'input>),
        Variant4(Option<Exponent<'input>>),
    }
    const __ACTION: &[i8] = &[
        // State 0
        0, 4, 17, 16, 2, 0, 0, 0, 0, 3,
        // State 1
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 2
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 3
        27, 0, 26, -4, 0, -4, 7, 8, -4, -4,
        // State 4
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 5
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 6
        27, 0, 26, 0, 0, 0, 0, 0, 0, 0,
        // State 7
        27, 0, 26, 0, 0, 0, 0, 0, 0, 0,
        // State 8
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 9
        0, 4, 17, 16, 2, 0, 0, 0, 0, 0,
        // State 10
        0, 0, 0, 18, 0, -12, 0, 0, -12, -12,
        // State 11
        0, 0, 0, 0, 0, 0, 0, 0, 5, 6,
        // State 12
        0, 0, 0, 0, 0, 0, 0, 0, -25, -25,
        // State 13
        0, 0, 0, 0, 0, 0, 0, 0, -8, -8,
        // State 14
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        // State 15
        0, 0, 0, 0, 0, -13, 0, 0, -13, -13,
        // State 16
        0, 0, 0, 23, 0, -15, 0, 0, -15, -15,
        // State 17
        0, 0, 0, 0, 0, -11, 0, 0, -11, -11,
        // State 18
        0, 0, 0, 0, 0, -27, 0, 0, 9, 10,
        // State 19
        0, 0, 0, 0, 0, -5, 0, 0, -5, -5,
        // State 20
        0, 0, 0, 0, 0, 30, 0, 0, 0, 0,
        // State 21
        0, 0, 0, 0, 0, 0, 0, 0, -26, -26,
        // State 22
        0, 0, 0, 0, 0, -14, 0, 0, -14, -14,
        // State 23
        0, 0, 0, -20, 0, -20, 0, 0, -20, -20,
        // State 24
        0, 0, 0, -3, 0, -3, 0, 0, -3, -3,
        // State 25
        0, 0, 0, -18, 0, -18, 0, 0, -18, -18,
        // State 26
        0, 0, 0, -19, 0, -19, 0, 0, -19, -19,
        // State 27
        0, 0, 0, 0, 0, 0, 0, 0, -9, -9,
        // State 28
        0, 0, 0, 0, 0, 0, 0, 0, -10, -10,
        // State 29
        0, 0, 0, 35, 0, -17, 0, 0, -17, -17,
        // State 30
        0, 0, 0, -21, 0, -21, 0, 0, -21, -21,
        // State 31
        0, 0, 0, -22, 0, -22, 0, 0, -22, -22,
        // State 32
        0, 0, 0, 0, 0, -6, 0, 0, -6, -6,
        // State 33
        0, 0, 0, 0, 0, -7, 0, 0, -7, -7,
        // State 34
        0, 0, 0, 0, 0, -16, 0, 0, -16, -16,
    ];
    fn __action(state: i8, integer: usize) -> i8 {
        __ACTION[(state as usize) * 10 + integer]
    }
    const __EOF_ACTION: &[i8] = &[
        // State 0
        0,
        // State 1
        0,
        // State 2
        0,
        // State 3
        -4,
        // State 4
        0,
        // State 5
        0,
        // State 6
        0,
        // State 7
        0,
        // State 8
        0,
        // State 9
        0,
        // State 10
        -12,
        // State 11
        -28,
        // State 12
        -25,
        // State 13
        -8,
        // State 14
        -29,
        // State 15
        -13,
        // State 16
        -15,
        // State 17
        -11,
        // State 18
        0,
        // State 19
        0,
        // State 20
        0,
        // State 21
        -26,
        // State 22
        -14,
        // State 23
        -20,
        // State 24
        -3,
        // State 25
        -18,
        // State 26
        -19,
        // State 27
        -9,
        // State 28
        -10,
        // State 29
        -17,
        // State 30
        -21,
        // State 31
        -22,
        // State 32
        0,
        // State 33
        0,
        // State 34
        -16,
    ];
    fn __goto(state: i8, nt: usize) -> i8 {
        match nt {
            1 => 10,
            2 => 18,
            3 => 11,
            4 => match state {
                1 => 19,
                2 => 21,
                4 => 27,
                5 => 28,
                8 => 32,
                9 => 33,
                _ => 12,
            },
            5 => match state {
                6 => 30,
                7 => 31,
                _ => 23,
            },
            6 => 24,
            8 => 13,
            9 => 20,
            10 => 14,
            _ => 0,
        }
    }
    #[allow(clippy::needless_raw_string_hashes)]
    const __TERMINAL: &[&str] = &[
        r###"ZERO"###,
        r###"SYMBOL"###,
        r###"POSITIVE"###,
        r###"ANNOTATION"###,
        r###""(""###,
        r###"")""###,
        r###""+""###,
        r###""-""###,
        r###"".""###,
        r###""/""###,
    ];
    fn __expected_tokens(__state: i8) -> alloc::vec::Vec<alloc::string::String> {
        __TERMINAL.iter().enumerate().filter_map(|(index, terminal)| {
            let next_state = __action(__state, index);
            if next_state == 0 {
                None
            } else {
                Some(alloc::string::ToString::to_string(terminal))
            }
        }).collect()
    }
    fn __expected_tokens_from_states<
        'input,
        '__2,
        S,
    >(
        __states: &[i8],
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> alloc::vec::Vec<alloc::string::String>
    where
        S: Semantics,
        S: '__2,
    {
        __TERMINAL.iter().enumerate().filter_map(|(index, terminal)| {
            if __accepts(None, __states, Some(index), core::marker::PhantomData::<(&(), S)>) {
                Some(alloc::string::ToString::to_string(terminal))
            } else {
                None
            }
        }).collect()
    }
    struct __StateMachine<'input, '__2, S>
    where S: Semantics, S: '__2
    {
        semantics: &'__2 S,
        input: &'input str,
        __phantom: core::marker::PhantomData<(&'input (), S)>,
    }
    impl<'input, '__2, S> __state_machine::ParserDefinition for __StateMachine<'input, '__2, S>
    where S: Semantics, S: '__2
    {
        type Location = usize;
        type Error = S::Error;
        type Token = Token<'input>;
        type TokenIndex = usize;
        type Symbol = __Symbol<'input, S>;
        type Success = S::Value;
        type StateIndex = i8;
        type Action = i8;
        type ReduceIndex = i8;
        type NonterminalIndex = usize;

        #[inline]
        fn start_location(&self) -> Self::Location {
              Default::default()
        }

        #[inline]
        fn start_state(&self) -> Self::StateIndex {
              0
        }

        #[inline]
        fn token_to_index(&self, token: &Self::Token) -> Option<usize> {
            __token_to_integer(token, core::marker::PhantomData::<(&(), S)>)
        }

        #[inline]
        fn action(&self, state: i8, integer: usize) -> i8 {
            __action(state, integer)
        }

        #[inline]
        fn error_action(&self, state: i8) -> i8 {
            __action(state, 10 - 1)
        }

        #[inline]
        fn eof_action(&self, state: i8) -> i8 {
            __EOF_ACTION[state as usize]
        }

        #[inline]
        fn goto(&self, state: i8, nt: usize) -> i8 {
            __goto(state, nt)
        }

        fn token_to_symbol(&self, token_index: usize, token: Self::Token) -> Self::Symbol {
            __token_to_symbol(token_index, token, core::marker::PhantomData::<(&(), S)>)
        }

        fn expected_tokens(&self, state: i8) -> alloc::vec::Vec<alloc::string::String> {
            __expected_tokens(state)
        }

        fn expected_tokens_from_states(&self, states: &[i8]) -> alloc::vec::Vec<alloc::string::String> {
            __expected_tokens_from_states(states, core::marker::PhantomData::<(&(), S)>)
        }

        #[inline]
        fn uses_error_recovery(&self) -> bool {
            false
        }

        #[inline]
        fn error_recovery_symbol(
            &self,
            recovery: __state_machine::ErrorRecovery<Self>,
        ) -> Self::Symbol {
            panic!("error recovery not enabled for this grammar")
        }

        fn reduce(
            &mut self,
            action: i8,
            start_location: Option<&Self::Location>,
            states: &mut alloc::vec::Vec<i8>,
            symbols: &mut alloc::vec::Vec<__state_machine::SymbolTriple<Self>>,
        ) -> Option<__state_machine::ParseResult<Self>> {
            __reduce(
                self.semantics,
                self.input,
                action,
                start_location,
                states,
                symbols,
                core::marker::PhantomData::<(&(), S)>,
            )
        }

        fn simulate_reduce(&self, action: i8) -> __state_machine::SimulatedReduce<Self> {
            __simulate_reduce(action, core::marker::PhantomData::<(&(), S)>)
        }
    }
    fn __token_to_integer<
        'input,
        S,
    >(
        __token: &Token<'input>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> Option<usize>
    where
        S: Semantics,
    {
        #[warn(unused_variables)]
        match __token {
            Token(0, _) if true => Some(0),
            Token(1, _) if true => Some(1),
            Token(2, _) if true => Some(2),
            Token(4, _) if true => Some(3),
            Token(5, _) if true => Some(4),
            Token(6, _) if true => Some(5),
            Token(7, _) if true => Some(6),
            Token(8, _) if true => Some(7),
            Token(9, _) if true => Some(8),
            Token(10, _) if true => Some(9),
            _ => None,
        }
    }
    fn __token_to_symbol<
        'input,
        S,
    >(
        __token_index: usize,
        __token: Token<'input>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> __Symbol<'input, S>
    where
        S: Semantics,
    {
        #[allow(clippy::manual_range_patterns)]match __token_index {
            0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 => match __token {
                Token(0, __tok0) | Token(1, __tok0) | Token(2, __tok0) | Token(4, __tok0) | Token(5, __tok0) | Token(6, __tok0) | Token(7, __tok0) | Token(8, __tok0) | Token(9, __tok0) | Token(10, __tok0) if true => __Symbol::Variant0(__tok0),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    }
    fn __simulate_reduce<
        'input,
        '__2,
        S,
    >(
        __reduce_index: i8,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> __state_machine::SimulatedReduce<__StateMachine<'input, '__2, S>>
    where
        S: Semantics,
        S: '__2,
    {
        match __reduce_index {
            0 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 0,
                }
            }
            1 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 0,
                    nonterminal_produced: 0,
                }
            }
            2 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 1,
                }
            }
            3 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 1,
                }
            }
            4 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 2,
                }
            }
            5 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 3,
                    nonterminal_produced: 2,
                }
            }
            6 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 3,
                    nonterminal_produced: 2,
                }
            }
            7 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 3,
                }
            }
            8 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 3,
                    nonterminal_produced: 3,
                }
            }
            9 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 3,
                    nonterminal_produced: 3,
                }
            }
            10 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 4,
                }
            }
            11 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 4,
                }
            }
            12 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 4,
                }
            }
            13 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 4,
                }
            }
            14 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 4,
                }
            }
            15 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 4,
                    nonterminal_produced: 4,
                }
            }
            16 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 3,
                    nonterminal_produced: 4,
                }
            }
            17 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 5,
                }
            }
            18 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 5,
                }
            }
            19 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 6,
                }
            }
            20 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 6,
                }
            }
            21 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 6,
                }
            }
            22 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 7,
                }
            }
            23 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 0,
                    nonterminal_produced: 7,
                }
            }
            24 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 8,
                }
            }
            25 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 2,
                    nonterminal_produced: 8,
                }
            }
            26 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 9,
                }
            }
            27 => {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop: 1,
                    nonterminal_produced: 10,
                }
            }
            28 => __state_machine::SimulatedReduce::Accept,
            _ => panic!("invalid reduction index {__reduce_index}")
        }
    }
    pub struct UnitParser {
        builder: __lalrpop_util::lexer::MatcherBuilder,
        _priv: (),
    }

    impl Default for UnitParser { fn default() -> Self { Self::new() } }
    impl UnitParser {
        pub fn new() -> UnitParser {
            let __builder = super::__intern_token::new_builder();
            UnitParser {
                builder: __builder,
                _priv: (),
            }
        }

        #[allow(dead_code)]
        pub fn parse<
            'input,
            S,
        >(
            &self,
            semantics: &S,
            input: &'input str,
        ) -> Result<S::Value, __lalrpop_util::ParseError<usize, Token<'input>, S::Error>>
        where
            S: Semantics,
        {
            let mut __tokens = self.builder.matcher(input);
            __state_machine::Parser::drive(
                __StateMachine {
                    semantics,
                    input,
                    __phantom: core::marker::PhantomData::<(&(), S)>,
                },
                __tokens,
            )
        }
    }
    fn __accepts<
        'input,
        '__2,
        S,
    >(
        __error_state: Option<i8>,
        __states: &[i8],
        __opt_integer: Option<usize>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> bool
    where
        S: Semantics,
        S: '__2,
    {
        let mut __states = __states.to_vec();
        __states.extend(__error_state);
        loop {
            let mut __states_len = __states.len();
            let __top = __states[__states_len - 1];
            let __action = match __opt_integer {
                None => __EOF_ACTION[__top as usize],
                Some(__integer) => __action(__top, __integer),
            };
            if __action == 0 { return false; }
            if __action > 0 { return true; }
            let (__to_pop, __nt) = match __simulate_reduce(-(__action + 1), core::marker::PhantomData::<(&(), S)>) {
                __state_machine::SimulatedReduce::Reduce {
                    states_to_pop, nonterminal_produced
                } => (states_to_pop, nonterminal_produced),
                __state_machine::SimulatedReduce::Accept => return true,
            };
            __states_len -= __to_pop;
            __states.truncate(__states_len);
            let __top = __states[__states_len - 1];
            let __next_state = __goto(__top, __nt);
            __states.push(__next_state);
        }
    }
    fn __reduce<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __action: i8,
        __lookahead_start: Option<&usize>,
        __states: &mut alloc::vec::Vec<i8>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> Option<Result<S::Value,__lalrpop_util::ParseError<usize, Token<'input>, S::Error>>>
    where
        S: Semantics,
    {
        let (__pop_states, __nonterminal) = match __action {
            0 => {
                __reduce0(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            1 => {
                __reduce1(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            2 => {
                // Annotatable = SYMBOL, Exponent => ActionFn(31);
                assert!(__symbols.len() >= 2);
                let __sym1 = __pop_Variant3(__symbols);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym1.2.clone();
                let __nt = match super::__action31::<S>(semantics, input, __sym0, __sym1) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (2, 1)
            }
            3 => {
                // Annotatable = SYMBOL => ActionFn(32);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym0.2.clone();
                let __nt = match super::__action32::<S>(semantics, input, __sym0) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (1, 1)
            }
            4 => {
                __reduce4(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            5 => {
                // Chain<Component> = Chain<Component>, ".", Component => ActionFn(20);
                assert!(__symbols.len() >= 3);
                let __sym2 = __pop_Variant2(__symbols);
                let __sym1 = __pop_Variant0(__symbols);
                let __sym0 = __pop_Variant2(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym2.2.clone();
                let __nt = match super::__action20::<S>(semantics, input, __sym0, __sym1, __sym2) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (3, 2)
            }
            6 => {
                // Chain<Component> = Chain<Component>, "/", Component => ActionFn(21);
                assert!(__symbols.len() >= 3);
                let __sym2 = __pop_Variant2(__symbols);
                let __sym1 = __pop_Variant0(__symbols);
                let __sym0 = __pop_Variant2(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym2.2.clone();
                let __nt = match super::__action21::<S>(semantics, input, __sym0, __sym1, __sym2) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (3, 2)
            }
            7 => {
                __reduce7(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            8 => {
                // Chain<Leading> = Chain<Leading>, ".", Component => ActionFn(23);
                assert!(__symbols.len() >= 3);
                let __sym2 = __pop_Variant2(__symbols);
                let __sym1 = __pop_Variant0(__symbols);
                let __sym0 = __pop_Variant2(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym2.2.clone();
                let __nt = match super::__action23::<S>(semantics, input, __sym0, __sym1, __sym2) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (3, 3)
            }
            9 => {
                // Chain<Leading> = Chain<Leading>, "/", Component => ActionFn(24);
                assert!(__symbols.len() >= 3);
                let __sym2 = __pop_Variant2(__symbols);
                let __sym1 = __pop_Variant0(__symbols);
                let __sym0 = __pop_Variant2(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym2.2.clone();
                let __nt = match super::__action24::<S>(semantics, input, __sym0, __sym1, __sym2) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (3, 3)
            }
            10 => {
                __reduce10(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            11 => {
                __reduce11(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            12 => {
                __reduce12(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            13 => {
                // Component = POSITIVE, ANNOTATION => ActionFn(27);
                assert!(__symbols.len() >= 2);
                let __sym1 = __pop_Variant0(__symbols);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym1.2.clone();
                let __nt = match super::__action27::<S>(semantics, input, __sym0, __sym1) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (2, 4)
            }
            14 => {
                // Component = POSITIVE => ActionFn(28);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym0.2.clone();
                let __nt = match super::__action28::<S>(semantics, input, __sym0) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (1, 4)
            }
            15 => {
                // Component = "(", Term, ")", ANNOTATION => ActionFn(29);
                assert!(__symbols.len() >= 4);
                let __sym3 = __pop_Variant0(__symbols);
                let __sym2 = __pop_Variant0(__symbols);
                let __sym1 = __pop_Variant2(__symbols);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym3.2.clone();
                let __nt = match super::__action29::<S>(semantics, input, __sym0, __sym1, __sym2, __sym3) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (4, 4)
            }
            16 => {
                // Component = "(", Term, ")" => ActionFn(30);
                assert!(__symbols.len() >= 3);
                let __sym2 = __pop_Variant0(__symbols);
                let __sym1 = __pop_Variant2(__symbols);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym2.2.clone();
                let __nt = match super::__action30::<S>(semantics, input, __sym0, __sym1, __sym2) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (3, 4)
            }
            17 => {
                __reduce17(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            18 => {
                __reduce18(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            19 => {
                __reduce19(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            20 => {
                __reduce20(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            21 => {
                __reduce21(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            22 => {
                __reduce22(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            23 => {
                __reduce23(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            24 => {
                __reduce24(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            25 => {
                // Leading = "/", Component => ActionFn(4);
                assert!(__symbols.len() >= 2);
                let __sym1 = __pop_Variant2(__symbols);
                let __sym0 = __pop_Variant0(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym1.2.clone();
                let __nt = match super::__action4::<S>(semantics, input, __sym0, __sym1) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                __symbols.push((__start, __Symbol::Variant2(__nt), __end));
                (2, 8)
            }
            26 => {
                __reduce26(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            27 => {
                __reduce27(semantics, input, __lookahead_start, __symbols, core::marker::PhantomData::<(&(), S)>)
            }
            28 => {
                // __Unit = Unit => ActionFn(0);
                let __sym0 = __pop_Variant2(__symbols);
                let __start = __sym0.0.clone();
                let __end = __sym0.2.clone();
                let __nt = super::__action0::<S>(semantics, input, __sym0);
                return Some(Ok(__nt));
            }
            _ => panic!("invalid action code {__action}")
        };
        let __states_len = __states.len();
        __states.truncate(__states_len - __pop_states);
        let __state = *__states.last().unwrap();
        let __next_state = __goto(__state, __nonterminal);
        __states.push(__next_state);
        None
    }
    #[inline(never)]
    fn __symbol_type_mismatch() -> ! {
        panic!("symbol type mismatch")
    }
    fn __pop_Variant3<
      'input,
      S,
    >(
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>
    ) -> (usize, Exponent<'input>, usize)
     where S: Semantics
     {
        match __symbols.pop() {
            Some((__l, __Symbol::Variant3(__v), __r)) => (__l, __v, __r),
            _ => __symbol_type_mismatch()
        }
    }
    fn __pop_Variant4<
      'input,
      S,
    >(
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>
    ) -> (usize, Option<Exponent<'input>>, usize)
     where S: Semantics
     {
        match __symbols.pop() {
            Some((__l, __Symbol::Variant4(__v), __r)) => (__l, __v, __r),
            _ => __symbol_type_mismatch()
        }
    }
    fn __pop_Variant1<
      'input,
      S,
    >(
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>
    ) -> (usize, Option<&'input str>, usize)
     where S: Semantics
     {
        match __symbols.pop() {
            Some((__l, __Symbol::Variant1(__v), __r)) => (__l, __v, __r),
            _ => __symbol_type_mismatch()
        }
    }
    fn __pop_Variant2<
      'input,
      S,
    >(
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>
    ) -> (usize, S::Value, usize)
     where S: Semantics
     {
        match __symbols.pop() {
            Some((__l, __Symbol::Variant2(__v), __r)) => (__l, __v, __r),
            _ => __symbol_type_mismatch()
        }
    }
    fn __pop_Variant0<
      'input,
      S,
    >(
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>
    ) -> (usize, &'input str, usize)
     where S: Semantics
     {
        match __symbols.pop() {
            Some((__l, __Symbol::Variant0(__v), __r)) => (__l, __v, __r),
            _ => __symbol_type_mismatch()
        }
    }
    fn __reduce0<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // ANNOTATION? = ANNOTATION => ActionFn(17);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action17::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant1(__nt), __end));
        (1, 0)
    }
    fn __reduce1<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // ANNOTATION? =  => ActionFn(18);
        let __start = __lookahead_start.cloned().or_else(|| __symbols.last().map(|s| s.2.clone())).unwrap_or_default();
        let __end = __start.clone();
        let __nt = super::__action18::<S>(semantics, input, &__start, &__end);
        __symbols.push((__start, __Symbol::Variant1(__nt), __end));
        (0, 0)
    }
    fn __reduce4<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Chain<Component> = Component => ActionFn(19);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action19::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 2)
    }
    fn __reduce7<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Chain<Leading> = Leading => ActionFn(22);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action22::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 3)
    }
    fn __reduce10<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Component = Annotatable, ANNOTATION => ActionFn(25);
        assert!(__symbols.len() >= 2);
        let __sym1 = __pop_Variant0(__symbols);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym1.2.clone();
        let __nt = super::__action25::<S>(semantics, input, __sym0, __sym1);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (2, 4)
    }
    fn __reduce11<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Component = Annotatable => ActionFn(26);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action26::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 4)
    }
    fn __reduce12<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Component = ANNOTATION => ActionFn(6);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action6::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 4)
    }
    fn __reduce17<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Digits = POSITIVE => ActionFn(13);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action13::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant0(__nt), __end));
        (1, 5)
    }
    fn __reduce18<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Digits = ZERO => ActionFn(14);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action14::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant0(__nt), __end));
        (1, 5)
    }
    fn __reduce19<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Exponent = Digits => ActionFn(10);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action10::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant3(__nt), __end));
        (1, 6)
    }
    fn __reduce20<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Exponent = "+", Digits => ActionFn(11);
        assert!(__symbols.len() >= 2);
        let __sym1 = __pop_Variant0(__symbols);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym1.2.clone();
        let __nt = super::__action11::<S>(semantics, input, __sym0, __sym1);
        __symbols.push((__start, __Symbol::Variant3(__nt), __end));
        (2, 6)
    }
    fn __reduce21<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Exponent = "-", Digits => ActionFn(12);
        assert!(__symbols.len() >= 2);
        let __sym1 = __pop_Variant0(__symbols);
        let __sym0 = __pop_Variant0(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym1.2.clone();
        let __nt = super::__action12::<S>(semantics, input, __sym0, __sym1);
        __symbols.push((__start, __Symbol::Variant3(__nt), __end));
        (2, 6)
    }
    fn __reduce22<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Exponent? = Exponent => ActionFn(15);
        let __sym0 = __pop_Variant3(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action15::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant4(__nt), __end));
        (1, 7)
    }
    fn __reduce23<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Exponent? =  => ActionFn(16);
        let __start = __lookahead_start.cloned().or_else(|| __symbols.last().map(|s| s.2.clone())).unwrap_or_default();
        let __end = __start.clone();
        let __nt = super::__action16::<S>(semantics, input, &__start, &__end);
        __symbols.push((__start, __Symbol::Variant4(__nt), __end));
        (0, 7)
    }
    fn __reduce24<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Leading = Component => ActionFn(3);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action3::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 8)
    }
    fn __reduce26<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Term = Chain<Component> => ActionFn(2);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action2::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 9)
    }
    fn __reduce27<
        'input,
        S,
    >(
        semantics: &S,
        input: &'input str,
        __lookahead_start: Option<&usize>,
        __symbols: &mut alloc::vec::Vec<(usize,__Symbol<'input, S>,usize)>,
        _: core::marker::PhantomData<(&'input (), S)>,
    ) -> (usize, usize)
    where
        S: Semantics,
    {
        // Unit = Chain<Leading> => ActionFn(1);
        let __sym0 = __pop_Variant2(__symbols);
        let __start = __sym0.0.clone();
        let __end = __sym0.2.clone();
        let __nt = super::__action1::<S>(semantics, input, __sym0);
        __symbols.push((__start, __Symbol::Variant2(__nt), __end));
        (1, 10)
    }
}
#[allow(unused_imports)]
pub use self::__parse__Unit::UnitParser;
#[rustfmt::skip]
mod __intern_token {
    #![allow(unused_imports)]
    use lalrpop_util::ParseError;
    use crate::grammar::{Exponent, Semantics, Sign};
    #[allow(unused_extern_crates)]
    extern crate lalrpop_util as __lalrpop_util;
    #[allow(unused_imports)]
    use self::__lalrpop_util::state_machine as __state_machine;
    #[allow(unused_extern_crates)]
    extern crate alloc;
    pub fn new_builder() -> __lalrpop_util::lexer::MatcherBuilder {
        let __strs: &[(&str, bool)] = &[
            ("(?:0(?-u:[0-9])*)", false),
            ("(?:(?-u:[0-9])*((?:(?-u:[!\\#-'\\*,:-<>-Z\\\\\\^-z\\|\\~])|(?:\\[(?-u:[!-Z\\\\\\^-\\~])*\\])))((?:(?-u:[!\\#-'\\*,:-<>-Z\\\\\\^-z\\|\\~])|(?:\\[(?-u:[!-Z\\\\\\^-\\~])*\\])))*)", false),
            ("(?:(?-u:[1-9])(?-u:[0-9])*)", false),
            ("[a&&b]", true),
            ("(?:\\{(?-u:[!-z\\|\\~])*\\})", false),
            ("\\(", false),
            ("\\)", false),
            ("\\+", false),
            ("\\-", false),
            ("\\.", false),
            ("/", false),
        ];
        __lalrpop_util::lexer::MatcherBuilder::new(__strs.iter().copied()).unwrap()
    }
}
pub(crate) use self::__lalrpop_util::lexer::Token;

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action0<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action1<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action2<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action3<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action4<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, _, _): (usize, &'input str, usize),
    (_, component, _): (usize, S::Value, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.invert(component).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action5<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, simple, _): (usize, S::Value, usize),
    (_, _, _): (usize, Option<&'input str>, usize),
) -> S::Value
where
    S: Semantics,
{
    simple
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action6<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, &'input str, usize),
) -> S::Value
where
    S: Semantics,
{
    semantics.unity()
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action7<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, digits, _): (usize, &'input str, usize),
    (_, _, _): (usize, Option<&'input str>, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.factor(digits).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action8<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, _, _): (usize, &'input str, usize),
    (_, term, _): (usize, S::Value, usize),
    (_, _, _): (usize, &'input str, usize),
    (_, _, _): (usize, Option<&'input str>, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.parenthesized(term).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action9<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, symbol, _): (usize, &'input str, usize),
    (_, exponent, _): (usize, Option<Exponent<'input>>, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.simple(symbol, exponent).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action10<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, digits, _): (usize, &'input str, usize),
) -> Exponent<'input>
where
    S: Semantics,
{
    Exponent { sign: Sign::Implicit, digits }
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action11<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, _, _): (usize, &'input str, usize),
    (_, digits, _): (usize, &'input str, usize),
) -> Exponent<'input>
where
    S: Semantics,
{
    Exponent { sign: Sign::Plus, digits }
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action12<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, _, _): (usize, &'input str, usize),
    (_, digits, _): (usize, &'input str, usize),
) -> Exponent<'input>
where
    S: Semantics,
{
    Exponent { sign: Sign::Minus, digits }
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action13<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, &'input str, usize),
) -> &'input str
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action14<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, &'input str, usize),
) -> &'input str
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action15<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, Exponent<'input>, usize),
) -> Option<Exponent<'input>>
where
    S: Semantics,
{
    Some(__0)
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action16<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __lookbehind: &usize,
    __lookahead: &usize,
) -> Option<Exponent<'input>>
where
    S: Semantics,
{
    None
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action17<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, &'input str, usize),
) -> Option<&'input str>
where
    S: Semantics,
{
    Some(__0)
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action18<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __lookbehind: &usize,
    __lookahead: &usize,
) -> Option<&'input str>
where
    S: Semantics,
{
    None
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action19<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action20<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, left, _): (usize, S::Value, usize),
    (_, _, _): (usize, &'input str, usize),
    (_, right, _): (usize, S::Value, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.multiply(left, right).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action21<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, left, _): (usize, S::Value, usize),
    (_, _, _): (usize, &'input str, usize),
    (_, right, _): (usize, S::Value, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.divide(left, right).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action22<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, __0, _): (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    __0
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action23<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, left, _): (usize, S::Value, usize),
    (_, _, _): (usize, &'input str, usize),
    (_, right, _): (usize, S::Value, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.multiply(left, right).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes, clippy::just_underscores_and_digits, clippy::extra_unused_type_parameters)]
fn __action24<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    (_, left, _): (usize, S::Value, usize),
    (_, _, _): (usize, &'input str, usize),
    (_, right, _): (usize, S::Value, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    semantics.divide(left, right).map_err(|error| ParseError::User { error })
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action25<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, S::Value, usize),
    __1: (usize, &'input str, usize),
) -> S::Value
where
    S: Semantics,
{
    let __start0 = __1.0.clone();
    let __end0 = __1.2.clone();
    let __temp0 = __action17::<
    S,
    >(
        semantics,
        input,
        __1,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action5::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action26<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, S::Value, usize),
) -> S::Value
where
    S: Semantics,
{
    let __start0 = __0.2.clone();
    let __end0 = __0.2.clone();
    let __temp0 = __action18::<
    S,
    >(
        semantics,
        input,
        &__start0,
        &__end0,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action5::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action27<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
    __1: (usize, &'input str, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __1.0.clone();
    let __end0 = __1.2.clone();
    let __temp0 = __action17::<
    S,
    >(
        semantics,
        input,
        __1,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action7::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action28<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __0.2.clone();
    let __end0 = __0.2.clone();
    let __temp0 = __action18::<
    S,
    >(
        semantics,
        input,
        &__start0,
        &__end0,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action7::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action29<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
    __1: (usize, S::Value, usize),
    __2: (usize, &'input str, usize),
    __3: (usize, &'input str, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __3.0.clone();
    let __end0 = __3.2.clone();
    let __temp0 = __action17::<
    S,
    >(
        semantics,
        input,
        __3,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action8::<
    S,
    >(
        semantics,
        input,
        __0,
        __1,
        __2,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action30<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
    __1: (usize, S::Value, usize),
    __2: (usize, &'input str, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __2.2.clone();
    let __end0 = __2.2.clone();
    let __temp0 = __action18::<
    S,
    >(
        semantics,
        input,
        &__start0,
        &__end0,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action8::<
    S,
    >(
        semantics,
        input,
        __0,
        __1,
        __2,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action31<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
    __1: (usize, Exponent<'input>, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __1.0.clone();
    let __end0 = __1.2.clone();
    let __temp0 = __action15::<
    S,
    >(
        semantics,
        input,
        __1,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action9::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(unused_variables)]
#[allow(clippy::too_many_arguments, clippy::needless_lifetimes,
    clippy::just_underscores_and_digits, clippy::clone_on_copy, clippy::unit_arg)]
fn __action32<
    'input,
    S,
>(
    semantics: &S,
    input: &'input str,
    __0: (usize, &'input str, usize),
) -> Result<S::Value,__lalrpop_util::ParseError<usize,Token<'input>,S::Error>>
where
    S: Semantics,
{
    let __start0 = __0.2.clone();
    let __end0 = __0.2.clone();
    let __temp0 = __action16::<
    S,
    >(
        semantics,
        input,
        &__start0,
        &__end0,
    );
    let __temp0 = (__start0, __temp0, __end0);
    __action9::<
    S,
    >(
        semantics,
        input,
        __0,
        __temp0,
    )
}

#[allow(clippy::type_complexity, dead_code)]
pub trait __ToTriple<'input, S, >
where S: Semantics
{
    fn to_triple(self) -> Result<(usize,Token<'input>,usize), __lalrpop_util::ParseError<usize, Token<'input>, S::Error>>;
}

impl<'input, S, > __ToTriple<'input, S, > for (usize, Token<'input>, usize)
where S: Semantics
{
    fn to_triple(self) -> Result<(usize,Token<'input>,usize), __lalrpop_util::ParseError<usize, Token<'input>, S::Error>> {
        Ok(self)
    }
}
impl<'input, S, > __ToTriple<'input, S, > for Result<(usize, Token<'input>, usize), S::Error>
where S: Semantics
{
    fn to_triple(self) -> Result<(usize,Token<'input>,usize), __lalrpop_util::ParseError<usize, Token<'input>, S::Error>> {
        self.map_err(|error| __lalrpop_util::ParseError::User { error })
    }
}
