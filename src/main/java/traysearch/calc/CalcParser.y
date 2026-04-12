%{

import java.io.IOException;

%}

%token SUB
%token ADD
%token MULT
%token DIV
%token MOD
%token POW
%token NEG
%token POS

%token PARENT
%token PARENT_END
%token POWF
%token SQRT CBRT
%token LOG LOG10 EXP
%token SIN COS TAN 
%token ASIN ACOS ATAN
%token SINH COSH TANH
%token ATAN2 HYPOT 
%token MAX MIN
%token ABS FLOOR ROUND CEIL
%token TO_DEGREES TO_RADIANS
%token COMMA
%token PI
%token E
%token BIN HEX

%token ENDOFINPUT

%token <dval> VALUE INTVALUE
%type  <dval> exp

%left  LSHIFT RSHIFT
%left  SUB ADD
%left  MULT DIV MOD
%right POW
%left  FACTORIAL
%left  NEG POS

%%

input:	  exp ENDOFINPUT				{ this.value = String.valueOf($1).trim(); if (true) return 0; }
		| HEX PARENT exp PARENT_END		{ this.value = "0x" + Integer.toHexString((int) $3).trim(); if (true) return 0; }
		| BIN PARENT exp PARENT_END		{ this.value = "0b" + Integer.toString((int) $3, 2).trim(); if (true) return 0; }
		;

exp:	  VALUE									{ $$ = $1;					}
		| INTVALUE								{ $$ = $1;					}
		| VALUE	E INTVALUE						{ $$ = $1 * Math.pow(10, $3);		}
		| INTVALUE	E INTVALUE					{ $$ = $1 * Math.pow(10, $3);		}
		| PARENT exp PARENT_END					{ $$ = $2;					}
		| SUB exp  %prec NEG					{ $$ = - $2;				}
		| ADD exp  %prec POS					{ $$ = + $2;				}
		| exp MULT exp							{ $$ = $1 * $3;				}
		| exp DIV  exp							{ $$ = $1 / $3;				}
		| exp MOD  exp							{ $$ = $1 % $3;				}
		| exp ADD  exp							{ $$ = $1 + $3;				}
		| exp SUB  exp							{ $$ = $1 - $3;				}
		| exp POW  exp							{ $$ = Math.pow($1, $3);	}
		| exp LSHIFT exp						{ $$ = ((long) $1) << ((long) $3);	}
		| exp RSHIFT exp						{ $$ = ((long) $1) >> ((long) $3);	}
		| exp FACTORIAL							{ $$ = factorial((long) $1);	    }
		| POWF	PARENT exp COMMA exp PARENT_END	{ $$ = Math.pow($3, $5);	} 
		| SQRT	PARENT exp PARENT_END			{ $$ = Math.sqrt($3);		}
		| CBRT	PARENT exp PARENT_END			{ $$ = Math.cbrt($3);		}
		| LOG	PARENT exp PARENT_END			{ $$ = Math.log($3);		}
		| LOG10	PARENT exp PARENT_END			{ $$ = Math.log10($3);		}
		| EXP	PARENT exp PARENT_END			{ $$ = Math.exp($3);		}
		| SIN	PARENT exp PARENT_END			{ $$ = Math.sin($3);		}
		| COS	PARENT exp PARENT_END			{ $$ = Math.cos($3);		}
		| TAN	PARENT exp PARENT_END			{ $$ = Math.tan($3);		}
		| ASIN	PARENT exp PARENT_END			{ $$ = Math.asin($3);		}
		| ACOS	PARENT exp PARENT_END			{ $$ = Math.acos($3);		}
		| ATAN	PARENT exp PARENT_END			{ $$ = Math.atan($3);		}
		| SINH	PARENT exp PARENT_END			{ $$ = Math.sinh($3);		}
		| COSH	PARENT exp PARENT_END			{ $$ = Math.cosh($3);		}
		| TANH	PARENT exp PARENT_END			{ $$ = Math.tanh($3);		}
		| ATAN2 PARENT exp COMMA exp PARENT_END	{ $$ = Math.atan2($3, $5);	} 
		| HYPOT PARENT exp COMMA exp PARENT_END	{ $$ = Math.hypot($3, $5);	} 
		| MAX   PARENT exp COMMA exp PARENT_END	{ $$ = Math.max($3, $5);	} 
		| MIN   PARENT exp COMMA exp PARENT_END	{ $$ = Math.min($3, $5);	}
		| ABS	PARENT exp PARENT_END			{ $$ = Math.abs($3);		}
		| FLOOR	PARENT exp PARENT_END			{ $$ = Math.floor($3);		}
		| ROUND	PARENT exp PARENT_END			{ $$ = Math.round($3);		}
		| CEIL	PARENT exp PARENT_END			{ $$ = Math.ceil($3);		}
		| TO_DEGREES PARENT exp PARENT_END		{ $$ = Math.toDegrees($3);	}
		| TO_RADIANS PARENT exp PARENT_END		{ $$ = Math.toRadians($3);	}
		| PI									{ $$ = Math.PI;				}
		| E										{ $$ = Math.E;				}
		;

%%

	private CalcParserYylex	 lexer		  = null;
	private String			 value		  = null;
	private ParseException	 exception	  = null;

	private CalcParser(String expression) throws IOException, ParseException
	{
		this.lexer = new CalcParserYylex(expression, this);
	}

	private int yylex()
	{
		try
		{
			return this.lexer.yylex();
		}
		catch (IOException e)
		{
			this.yyerror(e);
			return -1;
		}
	}

	void yyerror(String message)
	{
		if (exception == null)
			exception = new ParseException(message);
	}

	void yyerror(Exception newException)
	{
		if (exception == null)
			exception = new ParseException(newException.getMessage());
	}
	
	long factorial(long n)
	{
		long value = 1;	
	
		for (int i = 2; i <= n; i ++)
			value *= i;
			
		return value;
	}

	static public String calculate(String expression) throws ParseException
	{
		try
		{
			CalcParser yyparser = new CalcParser(expression);

			if (yyparser.yyparse() == -1)
				yyparser.yyerror("INTERNAL ERROR");

			if (yyparser.exception != null)
				throw yyparser.exception;

			return yyparser.value;
		}
		catch(IOException e)
		{
			throw new RuntimeException(e);
		}
	}
