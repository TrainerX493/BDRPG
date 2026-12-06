# Simultaneously applicable movement forces cannot overlap

**Ice Traversal** and **Directional Force** are distinct **Forced Movement** behaviors. At most one Forced Movement behavior may apply at a time to a given **Supporting Surface** (Master §9). Separate vertical surfaces, and environmental states that are demonstrably mutually exclusive, may carry different forces. The Master lists "exclusive force assignments" in its formal law catalog (§14). The record gives no further rationale.

## Consequences

Authoring must prevent an overlapping **Force Assignment** (Master §9: "prevent overlapping simultaneously applicable force behaviors"). Ice stops the entity on the first location without ice, not on the last ice location. A **Traversal Interruption** suspends forced movement and resumes it after revalidation, without retriggering the same event.
