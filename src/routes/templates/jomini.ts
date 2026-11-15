export type JominiNode = {
    key: string;
    operator: string;
    value: string | JominiNode[];
};

// todo: añadir operador == (sólo en can_edit_rite_trigger -> rite.head_of_rite == root)
export function parseJomini(fileData: string): JominiNode[] {
    const tokens = tokenize(fileData);
    const [nodes] = parseBlock(tokens, 0);
    return nodes;
}

/**
 * Strips comments and spaces and tokenizes the file,
 * so it returns the data read all separated (keys, values, operators or {, })
 * @param fileData 
 * @returns 
 */
function tokenize(fileData: string): string[] {
    return fileData
        .split('\n') // divides by line
        .map(line => line.replace(/#.*/g, '').trim()) // strips comments desde # hasta el final de la línea
        .filter(Boolean) // filters out falsy values  https://mikebifulco.com/posts/javascript-filter-boolean .filter(Boolean) is used to remove null and undefined values from an array)
        .join('\n') // joins lines con salto de línea
        // tokenizes: splits a string into an array of tokens by separating words at spaces while keeping {, } and operators as standalone items
        // \s (whitespace) splits on one or more spaces or tabs, discarding the spaces themselves
        // (?=[{}<>]|[?!]=|(?<![<>?!])=) (Positive Lookahead): splits before {, }, <, >, !=, ?=, or an = that is not preceded by <, >, !, ?.
        // (?<=[{}=]|[<>](?!=)) (Positive Lookbehind): splits after {, }, =, or a </> that is not followed by =. 
        .split(/\s+|(?=[{}<>]|[?!]=|(?<![<>?!])=)|(?<=[{}=]|[<>](?!=))/)
        .filter(t => t.trim().length > 0); // filters out empty tokens
}

/**
 * Fills the nodes recursively
 * @param tokens Data tokens
 * @param pos Position
 * @returns List of JominiNodes with the position of the tokens
 */
function parseBlock(tokens: string[], pos: number): [JominiNode[], number] {
    const nodes: JominiNode[] = [];

    while (pos < tokens.length) {
        // Each token can be:
        // {
        // }
        // OPERATOR (=, >, <, >=, <=)       puede ser "==" pero es RARÍSIMO
        // KEY 
        // VALUE
        const token = tokens[pos];

        // If the token is the end of a node, it jumps over it
        if (token === '}') return [nodes, pos + 1];

        // First token in the file is *always* a KEY, never a {
        // (puedes confirmarlo mediante regex "^\{" )
        const key = token;
        const op = tokens[pos + 1];

        // If the token next to the actual one is not an OPERATOR
        // jumps over it and to the next one that will either be a KEY or a }
        const operators = ['=', '>', '<', '>=', '<=', '!=', '?=']
        if (!operators.includes(op)) { pos++; continue; }

        // If the token next to the actual IS an OPERATOR (the token is a KEY)
        // takes the next token to the OPERATOR, which is either a { or a VALUE
        // pos = token = key = KEY
        // pos+1 = OPERATOR
        // pos+2 = { or VALUE
        const next = tokens[pos + 2];

        if (next === '{') {
            // pos + 3 because if pos+2 = {, then
            // pos = token = key = KEY
            // pos+1 = OPERATOR
            // pos+2 = next = {
            // pos+3 = KEY
            const [children, newPos] = parseBlock(tokens, pos + 3);
            nodes.push({ key, operator: op, value: children });
            pos = newPos;
        } else {
            // pos = token = key = KEY
            // pos+1 = OPERATOR
            // pos+2 = next = VALUE
            nodes.push({ key, operator: op, value: next });
            // pos+3 = } or KEY
            pos += 3;
        }
    }

    return [nodes, pos];
}
 