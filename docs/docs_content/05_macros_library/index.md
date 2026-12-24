**GritShield** brings Spring Boot/JPA-style **declarative development** to Rust, but with a critical twist: **all the magic happens at compile time, as possible**.

Spring boot parses method names at runtime, Rust's type system make that approach awkward and less idiomatic, so we can achieve the same developer experience with compile-time code generation.

**Exactly the same Spring Boot patterns**

|Spring Boot Pattern|GritShield Equivalent|
|---|---|
|`@Entity` + Repository|`#[derive(GritModel)]`|
|`@Autowired`|`#[derive(GritComponent)]`|
|`@RestController` + `@GetMapping`|`#[controller]` + `#[get]`|
|`@OneToMany` / `@ManyToOne`|`#[derive(GritRelation)]`|
|`@Schema` (OpenAPI)|`#[derive(GritSchema)]`|
|`@ExceptionHandler`|`#[catch]`|
|`@Transactional`|`#[transactional]`|
|`@EventListener`|`GritEvent`|
|`@Scheduled`|`GritJob`|
|Admin panels|`#[derive(GritAdmin)]`|
|Custom admin actions|`#[action]`|