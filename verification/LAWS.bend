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

# Membership splits over append. With the one-element laws above and same_eq,
# this fixes node_of and link_of on every graph.
law node_of_append:
  for ns: List<&2, Nat>
  for +ms: List<&2, Nat>
  for +ls: List<&2, Link>
  for +y: Nat
  {node_of(Graph{List.append(&2, Nat, ns, ms), ls}, y)
    == Bool.or(node_of(Graph{ns, ls}, y), node_of(Graph{ms, ls}, y)) : Bool}

law link_of_append:
  for +ns: List<&2, Nat>
  for ls: List<&2, Link>
  for +ks: List<&2, Link>
  for +a: Nat
  for +b: Nat
  {link_of(Graph{ns, List.append(&2, Link, ls, ks)}, a, b)
    == Bool.or(link_of(Graph{ns, ls}, a, b), link_of(Graph{ns, ks}, a, b)) : Bool}

# A graph with no links is well formed, joined link lists are well formed
# exactly when each is, and one link is well formed exactly when both its ends
# are nodes. Together these fix wellformed on every graph.
law wellformed_nil:
  for ns: List<&2, Nat>
  {wellformed(Graph{ns, Nil{}}) == True{} : Bool}

law wellformed_append:
  for +ns: List<&2, Nat>
  for ls: List<&2, Link>
  for +ks: List<&2, Link>
  {wellformed(Graph{ns, List.append(&2, Link, ls, ks)})
    == Bool.and(wellformed(Graph{ns, ls}), wellformed(Graph{ns, ks})) : Bool}

law wellformed_one_link:
  for +ns: List<&2, Nat>
  for +a: Nat
  for +b: Nat
  {wellformed(Graph{ns, [Link{a, b}]})
    == Bool.and(node_of(Graph{ns, [Link{a, b}]}, a), node_of(Graph{ns, [Link{a, b}]}, b)) : Bool}
