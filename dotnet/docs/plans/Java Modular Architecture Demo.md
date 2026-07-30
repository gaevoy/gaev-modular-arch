# Java Modular Architecture Demo

## Context

The repo demonstrates one architectural idea — the **Dependency Inversion Principle applied at the module level** — implemented side by side in two ecosystems: [react/](react/) (npm workspaces + inversify) and [dotnet/](dotnet/) (class libraries + `Microsoft.Extensions.DependencyInjection`). Both split each feature into a *contract* module (interfaces + data types, zero dependencies) and an *impl* module (concrete classes), and let a single *host* wire contracts to implementations. An impl may depend on another feature's **contract**, never on its **impl** — and that rule is enforced by the module system, not by review.

This adds a third implementation, `java/`, expressing the same pattern the way a Java developer would: a Maven multi-module reactor, Spring Boot, constructor injection, `@Configuration` classes, and package-private implementation classes. It is a peer of `dotnet/` — same three features (User, Currency, Dashboard), same endpoints, same minimal-dependency ethos (no tests, no ArchUnit, no JPMS, no Lombok, no MapStruct).

The devcontainer already installs Java (Temurin 26.0.1). Maven is not installed, so the demo ships a Maven Wrapper — standard practice for any Java project and what makes `java/` runnable with no container rebuild.

---

## Stack

| Concern | Choice | Why |
|---|---|---|
| JDK | Java 26 (already in the devcontainer) | Spring Boot 4.1 is documented as compatible up to and including Java 26 |
| Build | Maven multi-module + Maven Wrapper 3.3.4 (`distributionType=only-script`, pinning Maven 3.9.16) | `<dependency>` reads as the direct parallel to `.csproj` `<ProjectReference>`; script-only wrapper means no binary jar committed |
| Framework | Spring Boot 4.1.0 | Spring's `ApplicationContext` is the analogue of `Microsoft.Extensions.DependencyInjection` |
| API docs | `springdoc-openapi-starter-webmvc-ui` 3.0.3 | Analogue of `Swashbuckle.AspNetCore` |

Nothing else. Contract modules declare **zero** dependencies.

> **Version note:** springdoc 3.0.3 is built against Spring Boot 4.0.5. It is expected to work on 4.1.0, but if Swagger UI fails at startup, pin `spring-boot-starter-parent` to `4.0.7` — no other change is needed.

---

## Concept mapping (.NET → Java)

| .NET | Java |
|---|---|
| `Gaev.User.Contracts` project | `user-contract` Maven module |
| `Gaev.User.Impl` project | `user-impl` Maven module |
| `Gaev.Host` / `Program.cs` | `host` module / `ModularArchApplication` |
| `<ProjectReference>` | `<dependency>` |
| `IServiceCollection` | Spring `ApplicationContext` |
| `RegistrationExtensions.AddUserFeature()` | `UserFeatureConfiguration` (`@Configuration` + `@Bean`) |
| `RegistrationExtensions.UseUserFeature()` (minimal API mapping) | `UserController` (`@RestController`), registered as a `@Bean` |
| `builder.Services.AddUserFeature()` | `@Import(UserFeatureConfiguration.class)` on the host |
| `internal sealed class` | package-private `final class` |
| `IUserService` / `UserService` | `UserService` (interface, no `I` prefix) / `InMemoryUserService` |
| `record UserDto(Guid Id, …)` | `record User(UUID id, …)` |
| `decimal`, `Task<T>`, `T?` | `BigDecimal`, plain sync return, `Optional<T>` |
| `Swashbuckle.AspNetCore` | `springdoc-openapi-starter-webmvc-ui` |

---

## Directory structure

```
java/
├── pom.xml                      ← aggregator; parent = spring-boot-starter-parent 4.1.0
├── mvnw · mvnw.cmd · .mvn/wrapper/maven-wrapper.properties
├── README.md
├── docs/plans/Java Modular Architecture Demo.md
├── host/
│   ├── pom.xml
│   └── src/main/java/com/gaev/modulararch/host/ModularArchApplication.java
│       src/main/resources/application.yaml
└── features/
    ├── user/
    │   ├── README.md
    │   ├── user-contract/pom.xml
    │   │   └── src/main/java/com/gaev/modulararch/user/contract/
    │   │       UserService.java · User.java · CreateUserRequest.java
    │   └── user-impl/pom.xml
    │       └── src/main/java/com/gaev/modulararch/user/impl/
    │           UserFeatureConfiguration.java · InMemoryUserService.java · UserController.java
    ├── currency/   (CurrencyService · ConversionResult | FixedRateCurrencyService · CurrencyController)
    └── dashboard/  (DashboardService · DashboardSummary | DefaultDashboardService · DashboardController)
```

Lowercase grouping folders under `features/` — matching the layout `dotnet/` settled on in [Group features into named subfolders under features.md](dotnet/docs/plans/Group%20features%20into%20named%20subfolders%20under%20features.md).

---

## Key implementation details

### Aggregator `java/pom.xml`

`<packaging>pom</packaging>`, parent `spring-boot-starter-parent:4.1.0` (`<relativePath/>`), `groupId` `com.gaev.modulararch`, `version` `1.0.0-SNAPSHOT`, `<java.version>26</java.version>`, and `<modules>` listing all seven paths. Every child module declares this pom as its parent, so all dependency versions are managed and no child specifies a version for a Spring artifact.

### Contract modules — zero dependencies

```xml
<!-- features/user/user-contract/pom.xml -->
<artifactId>user-contract</artifactId>
<!-- no <dependencies> element at all -->
```

Public API only: an interface plus records.

```java
public interface UserService {
    Optional<User> getUser(UUID id);
    List<User> listUsers();
    User createUser(CreateUserRequest request);
}

public record User(UUID id, String name, String email) {}
public record CreateUserRequest(String name, String email) {}
```

`Optional<User>` replaces C#'s `UserDto?`; sync returns replace `Task<T>` — `CompletableFuture` would be unidiomatic noise for a blocking Spring MVC app.

### Impl modules — own contract, other contracts, and Spring, but never a starter

```xml
<!-- features/dashboard/dashboard-impl/pom.xml -->
<dependency> dashboard-contract </dependency>
<dependency> user-contract      </dependency>   <!-- cross-feature: contract only -->
<dependency> currency-contract  </dependency>
<dependency> org.springframework:spring-context </dependency>
<dependency> org.springframework:spring-webmvc  </dependency>
```

Impl modules use `spring-context` + `spring-webmvc`, **not** `spring-boot-starter-webmvc` — the starter drags in an embedded Tomcat, which belongs to the host, not to a feature library. This is the deliberate parallel to .NET's `<FrameworkReference Include="Microsoft.AspNetCore.App" />`: the framework, not a server.

### The `@Configuration` convention — the analogue of `RegistrationExtensions`

Exactly one **public** class per impl module:

```java
@Configuration(proxyBeanMethods = false)
public class UserFeatureConfiguration {
    @Bean UserService userService() { return new InMemoryUserService(); }
    @Bean UserController userController(UserService userService) { return new UserController(userService); }
}
```

Everything else in the module is **package-private and `final`** — `InMemoryUserService`, `UserController`. This is the exact Java counterpart of the demo's `internal sealed class` choice: outside the package the concrete type is invisible, so the only way to obtain one is through the interface via the container. (Spring registers and invokes package-private beans fine — it calls `ReflectionUtils.makeAccessible`.)

### Controllers — annotation-based, registered explicitly

```java
@RestController
@RequestMapping("/users")
final class UserController {
    private final UserService users;
    UserController(UserService users) { this.users = users; }

    @GetMapping List<User> list() { return users.listUsers(); }

    @GetMapping("/{id}")
    ResponseEntity<User> get(@PathVariable UUID id) {
        return users.getUser(id).map(ResponseEntity::ok).orElseGet(() -> ResponseEntity.notFound().build());
    }

    @PostMapping
    ResponseEntity<User> create(@RequestBody CreateUserRequest request) {
        User user = users.createUser(request);
        return ResponseEntity.created(URI.create("/users/" + user.id())).body(user);
    }
}
```

`@RestController` is what Java developers expect; declaring it as a `@Bean` (rather than relying on component scan) keeps the host as the single explicit wiring point. `spring-boot-starter-parent` already enables `-parameters`, so `@PathVariable UUID id` resolves without an explicit name.

### Host — the one place that names every feature

```java
package com.gaev.modulararch.host;

@SpringBootApplication
@Import({ UserFeatureConfiguration.class,
          CurrencyFeatureConfiguration.class,
          DashboardFeatureConfiguration.class })
public class ModularArchApplication {
    public static void main(String[] args) { SpringApplication.run(ModularArchApplication.class, args); }
}
```

**The host must live in `com.gaev.modulararch.host`, not `com.gaev.modulararch`.** `@SpringBootApplication` implies `@ComponentScan` of its own package downward; putting the host in the parent package would silently sweep in every feature's classes and destroy the "explicit wiring" property the whole demo is about. This deserves a callout in the README.

`host/pom.xml` depends on all three contracts *and* all three impls (mirroring `Gaev.Host.csproj`), plus `spring-boot-starter-webmvc` and `springdoc-openapi-starter-webmvc-ui`, and applies `spring-boot-maven-plugin`.

### Feature implementations

- **`InMemoryUserService`** — `ConcurrentHashMap<UUID, User>` (singleton bean; the concurrent map is the natural Java choice where .NET used a plain `Dictionary`).
- **`FixedRateCurrencyService`** — `Map<Pair, BigDecimal>` built with `Map.of(...)`, where `private record Pair(String from, String to) {}` supplies the composite key C# got from a value tuple. Same six rates; same-currency short-circuits to rate 1; unknown pair throws `IllegalArgumentException`. Rounding via `setScale(2, RoundingMode.HALF_UP)`.
- **`DefaultDashboardService`** — constructor takes `UserService` and `CurrencyService`, both from contract modules. This is the cross-feature injection showcase: `dashboard-impl` has no compile-time path to `InMemoryUserService` or `FixedRateCurrencyService`, and its `pom.xml` makes that a build-time guarantee.

---

## Files to create / change

**New — `java/`** (the whole tree above): 1 aggregator pom + 7 module poms, 3 contract packages (interface + records), 3 impl packages (`*FeatureConfiguration`, service, controller), host application + `application.yaml`, `mvnw`/`mvnw.cmd`/`.mvn/wrapper/maven-wrapper.properties`.

**New — docs:** `java/README.md` (mirrors [dotnet/README.md](dotnet/README.md) section for section — overview, module-types table, mermaid dependency graph with the same colour classes, the `@Configuration` convention, cross-feature injection, the package-private note, the host-package note, features table, "How to Add a New Feature", getting started, endpoints table); `java/features/{user,currency,dashboard}/README.md` mirroring [dotnet/features/user/README.md](dotnet/features/user/README.md) (purpose, `**Owner:** John Doe`, key interfaces, endpoints, dependencies); `java/docs/plans/Java Modular Architecture Demo.md` — this plan, following the convention in [dotnet/docs/plans/](dotnet/docs/plans/) and [react/docs/plans/](react/docs/plans/).

**Modified:**
- [README.md](README.md) — add a Java column to the three-ecosystem comparison table (Language: Java 26 · Runtime: Spring Boot 4.1 · IoC: Spring `ApplicationContext` · Module unit: Maven module · Contract: `*-contract` module · Impl: `*-impl` module · Registration: `@Import(XxxFeatureConfiguration.class)`); add `pom.xml dependencies` to the "enforced by the module system" line under **Rules**; add `java/` to **Repo Layout** and link `java/README.md`.
- [.gitignore](.gitignore) — add a Java/Maven section: `target/`, `*.iml`, `.classpath`, `.project`, `.settings/`.
- [.devcontainer/devcontainer.json](.devcontainer/devcontainer.json) — add `"installMaven": true` to the `java:1` feature and rename `"name"` to include Java. Convenience only; `./mvnw` works today without a rebuild.

---

## Build order

1. `java/pom.xml` (aggregator) — needed before the wrapper can be generated.
2. Bootstrap Maven once, then generate the wrapper and drop the bootstrap:
   ```bash
   source /usr/local/sdkman/bin/sdkman-init.sh && sdk install maven 3.9.16
   cd /workspaces/gaev-modular-arch/java
   mvn -N wrapper:wrapper -Dmaven=3.9.16 -DdistributionType=only-script
   ```
   Fallback if SDKMAN is unavailable: unzip `maven-wrapper-distribution-3.3.4-bin.zip` from Maven Central and hand-write `.mvn/wrapper/maven-wrapper.properties`.
3. Three contract modules (poms + interfaces + records).
4. `user-impl` and `currency-impl` (independent of each other).
5. `dashboard-impl` (depends on user + currency contracts).
6. `host` (pom, `ModularArchApplication`, `application.yaml`).
7. READMEs, plan doc, root `README.md`, `.gitignore`, `devcontainer.json`.

---

## Verification

```bash
cd /workspaces/gaev-modular-arch/java
./mvnw package                                    # BUILD SUCCESS, 7 modules, zero warnings
java -jar host/target/host-1.0.0-SNAPSHOT.jar &   # starts on :8080
```

Endpoint parity with the .NET demo:

```bash
curl -s localhost:8080/users                                       # []
ID=$(curl -s -XPOST localhost:8080/users -H 'Content-Type: application/json' \
     -d '{"name":"Alice","email":"alice@example.com"}' | jq -r .id)   # 201 Created
curl -s localhost:8080/users/$ID                                   # Alice
curl -s 'localhost:8080/currency/convert?amount=100&from=USD&to=EUR'   # result 92.00, rate 0.92
curl -s localhost:8080/dashboard                                   # {"totalUsers":1,"sampleConversion":"100 USD = 92.00 EUR (rate 0.92)"}
curl -s -o /dev/null -w '%{http_code}\n' localhost:8080/v3/api-docs    # 200
```

Then open `http://localhost:8080/swagger-ui.html` and confirm all five operations are listed.

Architecture assertions:

```bash
# dashboard-impl resolves only contract modules — no impl module anywhere in its tree
./mvnw -q dependency:tree -pl features/dashboard/dashboard-impl | grep -c 'impl:jar'   # 0 (besides itself)

# no impl package is imported across features
grep -rn "modulararch\.\(user\|currency\)\.impl" features/dashboard/dashboard-impl/src   # no matches

# only *FeatureConfiguration is public in an impl module
grep -rn "^public " features/*/*-impl/src/main/java | grep -v FeatureConfiguration       # no matches
```

The last two are what make the demo's claim true rather than aspirational — worth running before declaring it done.

Finally, the dev loop for anyone extending it: `./mvnw install && ./mvnw -pl host spring-boot:run`.
