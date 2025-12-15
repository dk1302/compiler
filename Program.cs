// See https://aka.ms/new-console-template for more information
using System.Text.RegularExpressions;

namespace compiler
{
    class Program
    {
        static void Main(string[] args)
        {
            string file = "multi_digit.c";

            string contents = "";

            if (File.Exists(file))
            {
                // Read all the content in one string
                // and display the string
                contents = File.ReadAllText(file);
            }

            string valid_tokens =
                @"{|}|\(|\)|;|int|return|[a-zA-Z]\w*|[0-9]+"; // index of all valid
                                                              // tokens

            string check_id = @"[a-zA-Z]\w*";
            string check_int = @"[0-9]+";

            Regex pattern = new Regex(
                valid_tokens); // regular expression class for easy pattern matching

            var results = pattern.Matches(contents); // stores all tokens found

            int token_position = 0;

            Parsing parse = new Parsing();

            Component program = new Component("Program", 0, true, "");

            Component parse_check = parse.ParseProgram(program, results, token_position,
                                                       check_int, check_id);

            Component.printChildren(program);

            // Console.WriteLine(parse_check.info);
        }
    }

    class Component
    {
        public string data;
        public List<Component> children;
        // Counter keeps track of position in code file when searching through tokens
        public int token_position;
        public bool status;
        public string info;

        public Component(string data_value, int token_position_value,
                         bool status_code, string info_message)
        {
            data = data_value;
            children = new List<Component>();
            token_position = token_position_value;
            status = status_code;
            info = info_message;
        }

        public static void addChild(Component parent, Component child)
        {
            parent.children.Add(child);
        }

        // Function to print leaf nodes
        public static void printChildren(Component node)
        {
            Console.Write(node.data + " -> ");
            foreach (var child in node.children)
            {
                Console.Write(child.data + " ");
                Console.WriteLine();
            }

            foreach (var child in node.children)
            {
                printChildren(child);
            }
        }
    }

    class Parsing
    {
        public Component ParseProgram(Component program, MatchCollection tokens,
                                      int token_position, string check_int,
                                      string check_id)
        {
            Component function = ParseFunc(tokens, token_position, check_int, check_id);

            Component.addChild(program, function);

            return function;
        }

        public Component ParseFunc(MatchCollection tokens, int token_position,
                                   string check_int, string check_id)
        {
            Component func = new Component("", token_position, true, "All good!");

            Regex integer = new Regex(check_int);

            if (tokens[token_position].Value != "int")
            {
                func.status = false;
                func.info = "Function type is invalid!";
                return func;
            }

            func.data += tokens[token_position].Value + " ";
            token_position++;

            Regex id = new Regex(check_id);

            if (!id.IsMatch(tokens[token_position].Value))
            {
                func.status = false;
                func.info = "Invalid ID!";
                return func;
            }

            func.data += tokens[token_position].Value + " ";
            ;
            token_position++;

            if (tokens[token_position].Value != "(")
            {
                func.status = false;
                func.info = "Invalid syntax \"(\" !";
                return func;
            }

            func.data += tokens[token_position].Value;
            token_position++;

            if (tokens[token_position].Value != ")")
            {
                func.status = false;
                func.info = "Invalid syntax \")\" !";
                return func;
            }

            func.data += tokens[token_position].Value;
            token_position++;

            if (tokens[token_position].Value != "{")
            {
                func.status = false;
                func.info = "Invalid syntax \"{\" !";
                return func;
            }

            token_position++;

            Component statement = ParseStatement(tokens, token_position, check_int);

            if (!statement.status)
            {
                func.status = false;
                func.info = "Invalid statement, " + statement.info;
                return func;
            }

            token_position = statement.token_position;

            Component.addChild(func, statement);

            if (tokens[token_position].Value != "}")
            {
                func.status = false;
                func.info = "Invalid syntax \"}\" !";
                return func;
            }

            token_position++;

            func.token_position = token_position;

            return func;
        }

        public Component ParseStatement(MatchCollection tokens, int token_position,
                                        string check_int)
        {
            Component statement = new Component("", token_position, true, "All good!");

            if (tokens[token_position].Value != "return")
            {
                statement.status = false;
                statement.info = "Invalid command!";
                return statement;
            }

            statement.data += tokens[token_position].Value + " ";
            token_position++;

            Component expression = ParseExpression(tokens, token_position, check_int);

            if (!expression.status)
            {
                statement.status = false;
                statement.info = "Invalid expression, " + expression.info;
                return statement;
            }

            statement.data += tokens[token_position].Value;
            token_position = expression.token_position;

            Component.addChild(statement, expression);

            if (tokens[token_position].Value != ";")
            {
                statement.status = false;
                statement.info = "Invalid syntax \";\" !";
                return statement;
            }

            statement.data += tokens[token_position].Value;
            token_position++;

            statement.token_position = token_position;

            return statement;
        }

        public Component ParseExpression(MatchCollection tokens, int token_position,
                                         string check_int)
        {

            Component expression = new Component("", token_position, true, "All good!");

            Regex integer = new Regex(check_int);

            if (!integer.IsMatch(tokens[token_position].Value))
            {
                expression.status = false;
                expression.info = "Invalid type!";
                return expression;
            }

            expression.data += tokens[token_position].Value;
            token_position++;

            expression.token_position = token_position;

            return expression;
        }
    }
}
