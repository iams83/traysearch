
package traysearch.calc;

%%

%class CalcParserYylex
%byaccj

%{
    private CalcParser yyparser;

    public CalcParserYylex(String expression, CalcParser yyparser)
    {
        this(new CalcParserReader(expression));

        this.yyparser = yyparser;
    }

%}

SPC = [ \t\n\r]+

LINECOMMENT = \/\/ [^\n]* \n

HEX = "0x" [0-9a-fA-F]+

BIN = "0b" [01]+

INT = [0-9]+

FLT = {INT}? "." {INT}?

%%

\0                  { return CalcParser.ENDOFINPUT; }

"("                 { return CalcParser.PARENT; }

")"                 { return CalcParser.PARENT_END; }

"+"                 { return CalcParser.ADD; }

"-"                 { return CalcParser.SUB; }

"*"                 { return CalcParser.MULT; }

"/"                 { return CalcParser.DIV; }

"%"                 { return CalcParser.MOD; }

"**"                { return CalcParser.POW; }

"<<"                { return CalcParser.LSHIFT; }

">>"                { return CalcParser.RSHIFT; }

"!"                 { return CalcParser.FACTORIAL; }

"Math."? "pow"      { return CalcParser.POWF; }

"Math."? "sqrt"     { return CalcParser.SQRT; }

"Math."? "cbrt"     { return CalcParser.CBRT; }

"Math."? "log"      { return CalcParser.LOG; }

"Math."? "log10"    { return CalcParser.LOG10; }

"Math."? "exp"      { return CalcParser.EXP; }

"Math."? "sin"      { return CalcParser.SIN; }

"Math."? "cos"      { return CalcParser.COS; }

"Math."? "tan"      { return CalcParser.TAN; }

"Math."? "asin"     { return CalcParser.ASIN; }

"Math."? "acos"     { return CalcParser.ACOS; }

"Math."? "atan"     { return CalcParser.ATAN; }

"Math."? "atan2"    { return CalcParser.ATAN2; }

"Math."? "hypot"    { return CalcParser.HYPOT; }

"Math."? "max"      { return CalcParser.MAX; }

"Math."? "min"      { return CalcParser.MIN; }

"Math."? "abs"      { return CalcParser.ABS; }

"Math."? "floor"    { return CalcParser.FLOOR; }

"Math."? "round"    { return CalcParser.ROUND; }

"Math."? "ceil"     { return CalcParser.CEIL; }

"Math."? "toDegrees" { return CalcParser.TO_DEGREES; }

"Math."? "toRadians" { return CalcParser.TO_RADIANS; }

"Math."? "PI"       { return CalcParser.PI; }

"Math."? "E"        { return CalcParser.E; }

"Math."? "pi"       { return CalcParser.PI; }

"Math."? "e"        { return CalcParser.E; }

","                 { return CalcParser.COMMA; }

"hex"               { return CalcParser.HEX; }

"bin"               { return CalcParser.BIN; }

{INT}               { this.yyparser.yylval = new CalcParserVal(Long.parseLong(this.yytext()));
                    return CalcParser.INTVALUE; }

{BIN}               { this.yyparser.yylval = new CalcParserVal(Long.parseLong(this.yytext().substring(2), 2));
                    return CalcParser.VALUE; }

{HEX}               { this.yyparser.yylval = new CalcParserVal(Long.parseLong(this.yytext().substring(2), 16));
                    return CalcParser.VALUE; }

{FLT}               { this.yyparser.yylval = new CalcParserVal(Double.parseDouble(this.yytext()));
                    return CalcParser.VALUE; }

{SPC}               { }

[^]                 { this.yyparser.yyerror("Bad character '" + yytext() + "'");
                    return -1; }

