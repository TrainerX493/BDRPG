import Base

# Owner-approved deletion laws (#26). Changing a law, or any definition a law
# mentions, needs the owner's sign-off; docs/FORMAL-VERIFICATION.md records this
# file's SHA-256. Proofs live in PROOF.bend.

# A graph is any finite list of node IDs and any finite list of directed links.
type Link is Data:
  Link{src: Nat, dst: Nat}

type Graph is Data:
  Graph{nodes: List<&2, Nat>, links: List<&2, Link>}

# ID equality.
def same(a: Nat, b: Nat) -> Bool:
  match a b:
    case 0n 0n:
      True{}
    case 0n 1n+q:
      False{}
    case 1n+p 0n:
      False{}
    case 1n+p 1n+q:
      same(p, q)

# Node membership: y is a node of g.
def has_node(ns: List<&2, Nat>, +y: Nat) -> Bool:
  match ns:
    case Nil{}:
      False{}
    case Con{h, t}:
      Bool.or(same(h, y), has_node(t, y))

def node_of(g: Graph, y: Nat) -> Bool:
  match g:
    case Graph{ns, ls}:
      has_node(ns, y)

# Link membership: (a, b) is a link of g.
def has_link(ls: List<&2, Link>, +a: Nat, +b: Nat) -> Bool:
  match ls:
    case Nil{}:
      False{}
    case Con{Link{s, d}, t}:
      Bool.or(Bool.and(same(s, a), same(d, b)), has_link(t, a, b))

def link_of(g: Graph, a: Nat, b: Nat) -> Bool:
  match g:
    case Graph{ns, ls}:
      has_link(ls, a, b)

# Well-formedness: every link's src and dst are nodes of the graph.
def links_within(ls: List<&2, Link>, +ns: List<&2, Nat>) -> Bool:
  match ls:
    case Nil{}:
      True{}
    case Con{Link{s, d}, t}:
      Bool.and(Bool.and(has_node(ns, s), has_node(ns, d)), links_within(t, ns))

def wellformed(g: Graph) -> Bool:
  match g:
    case Graph{ns, ls}:
      links_within(ls, ns)

# Deletion: keep h in front of r when keep is True.
def put(-A: Data, keep: Bool, h: A, r: List<&2, A>) -> List<&2, A>:
  match keep:
    case False{}:
      r
    case True{}:
      h <> r

def keep_nodes(ns: List<&2, Nat>, +x: Nat) -> List<&2, Nat>:
  match ns:
    case Nil{}:
      Nil{}
    case Con{+h, t}:
      put(Nat, Bool.not(same(h, x)), h, keep_nodes(t, x))

def keep_links(ls: List<&2, Link>, +x: Nat) -> List<&2, Link>:
  match ls:
    case Nil{}:
      Nil{}
    case Con{Link{+s, +d}, t}:
      put(Link, Bool.and(Bool.not(same(s, x)), Bool.not(same(d, x))), Link{s, d}, keep_links(t, x))

# erase(g, x) removes node x and every link whose src or dst is x.
def erase(g: Graph, +x: Nat) -> Graph:
  match g:
    case Graph{ns, ls}:
      Graph{keep_nodes(ns, x), keep_links(ls, x)}

# A · Reference integrity.
law reference_integrity:
  for g: Graph
  for x: Nat
  for ok: {wellformed(g) == True{} : Bool}
  {wellformed(erase(g, x)) == True{} : Bool}

# B · Exact effect on nodes.
law node_effect:
  for g: Graph
  for x: Nat
  for y: Nat
  {node_of(erase(g, x), y) == Bool.and(Bool.not(same(y, x)), node_of(g, y)) : Bool}

# B · Exact effect on links.
law link_effect:
  for g: Graph
  for x: Nat
  for a: Nat
  for b: Nat
  {link_of(erase(g, x), a, b)
    == Bool.and(Bool.not(same(a, x)), Bool.and(Bool.not(same(b, x)), link_of(g, a, b))) : Bool}

# What the helpers mean.

# same is equality on Nat.
law same_refl:
  for a: Nat
  {same(a, a) == True{} : Bool}

law same_eq:
  for a: Nat
  for b: Nat
  for e: {same(a, b) == True{} : Bool}
  {a == b : Nat}

# A one-node graph holds exactly its node.
law node_of_one:
  for a: Nat
  for y: Nat
  for ls: List<&2, Link>
  {node_of(Graph{[a], ls}, y) == same(a, y) : Bool}

# A one-link graph holds exactly its link, in its direction.
law link_of_one:
  for ns: List<&2, Nat>
  for a: Nat
  for b: Nat
  for c: Nat
  for d: Nat
  {link_of(Graph{ns, [Link{a, b}]}, c, d) == Bool.and(same(a, c), same(b, d)) : Bool}

# Membership holds nothing in an empty list and splits over append, so with
# node_of_one and link_of_one it is fixed on every list.
law has_node_nil:
  for y: Nat
  {has_node(Nil{}, y) == False{} : Bool}

law has_node_append:
  for ns: List<&2, Nat>
  for +ms: List<&2, Nat>
  for +y: Nat
  {has_node(List.append(&2, Nat, ns, ms), y) == Bool.or(has_node(ns, y), has_node(ms, y)) : Bool}

law has_link_nil:
  for a: Nat
  for b: Nat
  {has_link(Nil{}, a, b) == False{} : Bool}

law has_link_append:
  for ls: List<&2, Link>
  for +ks: List<&2, Link>
  for +a: Nat
  for +b: Nat
  {has_link(List.append(&2, Link, ls, ks), a, b) == Bool.or(has_link(ls, a, b), has_link(ks, a, b)) : Bool}

# Well-formedness holds for no links, splits over append, and holds for one
# link exactly when both its ends are nodes, so it is fixed on every list.
law links_within_nil:
  for ns: List<&2, Nat>
  {links_within(Nil{}, ns) == True{} : Bool}

law links_within_append:
  for ls: List<&2, Link>
  for +ks: List<&2, Link>
  for +ns: List<&2, Nat>
  {links_within(List.append(&2, Link, ls, ks), ns)
    == Bool.and(links_within(ls, ns), links_within(ks, ns)) : Bool}

law wellformed_one_link:
  for +ns: List<&2, Nat>
  for a: Nat
  for b: Nat
  {wellformed(Graph{ns, [Link{a, b}]}) == Bool.and(has_node(ns, a), has_node(ns, b)) : Bool}
