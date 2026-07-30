# Plan: Java Modular Architecture Demo

## Context

Mirror the React and .NET modular architecture demos (DIP + IoC + contract/impl split) in Java. The React version separates features into `*-contract` and `*-impl` npm packages wired through an inversify container; the .NET version does the same with class library projects and `Microsoft.Extensions.DependencyInjection`. The Java version does it with Maven modules and Spring's application context. Spring MVC exposes each feature's endpoints; springdoc-openapi provides Swagger UI.

Same 3 features as React and .NET: **User**, **Currency**, **Dashboard**.

The demo must read as natural Java: no `I` prefix on interfaces, records for data, constructor injection, package-private implementations, `BigDecimal` for money, `Optional<T>` for absent results, plain synchronous returns rather than `CompletableFuture`.

---

## Directory Structure

```
java/
├── pom.xml                       ← aggregator; parent = spring-boot-starter-parent
├── mvnw · mvnw.cmd · .mvn/wrapper/maven-wrapper.properties
├── README.md
├── host/                         ← Spring Boot entry point + Swagger UI
└── features/
    ├── user/
    │   ├── user-contract/        ← UserService, User, CreateUserRequest — zero deps
    │   ├── user-impl/            ← InMemoryUserService, UserController, UserFeatureConfiguration
    │   └── README.md
    ├── currency/
    │   ├── currency-contract/
    │   ├── currency-impl/
    │   └── README.md
    └── dashboard/
        ├── dashboard-contract/
        ├── dashboard-impl/       ← depends on User + Currency contracts only
        └── README.md
```

**Rules mirroring React and .NET:**
- Contract modules: no `<dependencies>` element at all — not even Spring
- Impl modules: depend on own contract + any other *contract* modules, never another *impl*
- Impl modules use `spring-context` + `spring-webmvc`, not `spring-boot-starter-webmvc` — a feature library gets the framework, not an embedded server
- Host: depends on all contracts + all impls, and is the only module that names every feature

---

## The Java Equivalent of `AddXxxFeature` / `registerBundle`

Each impl module exposes **one** public class — a `@Configuration` declaring the feature's beans:

```java
@Configuration(proxyBeanMethods = false)
public class UserFeatureConfiguration {

    @Bean
    UserService userService() {
        return new InMemoryUserService();
    }

    @Bean
    UserController userController(UserService userService) {
        return new UserController(userService);
    }
}
```

The host imports all of them:

```java
@SpringBootApplication
@Import({ UserFeatureConfiguration.class,
          CurrencyFeatureConfiguration.class,
          DashboardFeatureConfiguration.class })
public class ModularArchApplication { … }
```

This is the DIP enforcement point: the host wires the container once at startup; nothing else references impl types.

Component scan and Spring Boot auto-configuration (`AutoConfiguration.imports`) were both rejected. They work, but they make the feature set implicit — nothing in the codebase would name the enabled features. Related constraint: the host must live in `com.gaev.modulararch.host`, not `com.gaev.modulararch`, or `@SpringBootApplication`'s implied `@ComponentScan` would sweep in the feature packages anyway and make the `@Import` decorative.

---

## 3 Features

### User
- `UserService` with `getUser(UUID) → Optional<User>`, `listUsers() → List<User>`, `createUser(CreateUserRequest) → User`
- `InMemoryUserService` backed by a `ConcurrentHashMap<UUID, User>` (singleton bean, so the concurrent map, not a plain `HashMap`)
- Endpoints: `GET /users`, `GET /users/{id}`, `POST /users`

### Currency
- `CurrencyService` with `convert(BigDecimal amount, String from, String to) → ConversionResult`
- `FixedRateCurrencyService` with a hard-coded rate table keyed by a private `record CurrencyPair(String from, String to)` — the Java stand-in for the C# value tuple key. Rounding via `setScale(2, RoundingMode.HALF_UP)`
- Endpoint: `GET /currency/convert?amount=100&from=USD&to=EUR`

### Dashboard
- `DefaultDashboardService` takes `UserService` + `CurrencyService` via constructor injection
- Returns `DashboardSummary` — user count + a sample USD→EUR conversion
- Demonstrates cross-feature injection: `dashboard-impl` depends only on *contract* modules
- Endpoint: `GET /dashboard`

---

## Module Dependency Graph

```
host
  ├── user-contract
  ├── currency-contract
  ├── dashboard-contract
  ├── user-impl          → user-contract
  ├── currency-impl      → currency-contract
  └── dashboard-impl     → dashboard-contract
                           + user-contract
                           + currency-contract
```

*The host depends on impl modules only to `@Import` their configuration classes. It never touches their concrete types — they are package-private.*

---

## Tech Stack

- Java 26 (Temurin, from the devcontainer's `java` feature)
- Spring Boot 4.1.0 — documented as compatible up to and including Java 26
- Spring MVC + Spring's built-in `ApplicationContext` (no third-party IoC container)
- `springdoc-openapi-starter-webmvc-ui` 3.0.3 for Swagger UI
- Maven multi-module + Maven Wrapper 3.3.4 pinning Maven 3.9.16, `distributionType=only-script` so no binary jar is committed

No other libraries.

---

## Implementation Order

1. `java/pom.xml` aggregator + all 7 module poms
2. Maven Wrapper: `mvn -N wrapper:wrapper -Dmaven=3.9.16 -DdistributionType=only-script`
3. Contract modules (interfaces + records, no logic)
4. `user-impl` + `currency-impl` (independent)
5. `dashboard-impl` (depends on User + Currency contracts)
6. `host` — `ModularArchApplication`, `application.yaml`
7. `README.md` ×4, root `README.md`, `.gitignore`, `devcontainer.json`

---

## README Contents (java/README.md)

- Overview and motivation (DIP at the Maven module level)
- Module types: contract / impl / host (with rules for each)
- Dependency graph diagram
- The `*FeatureConfiguration` convention and how it parallels `AddXxxFeature()` / `registerBundle`
- Why not component scan or auto-configuration; why the host sits in its own package
- Package-private implementations as the counterpart of `internal sealed`
- Cross-feature injection (Dashboard impl, constructor DI through contracts)
- How to add a new feature (checklist)
- Getting started (`./mvnw package`, `java -jar`)

---

## Verification

```bash
cd java
./mvnw package                                    # BUILD SUCCESS, 7 modules
java -jar host/target/host-1.0.0-SNAPSHOT.jar
# GET  /users → []
# POST /users {"name":"Alice","email":"alice@example.com"} → 201 with id
# GET  /users/{id} → Alice
# GET  /users/<unknown-uuid> → 404
# GET  /currency/convert?amount=100&from=USD&to=EUR → result 92.00, rate 0.92
# GET  /dashboard → {"totalUsers":1,"sampleConversion":"100 USD = 92.00 EUR (rate 0.92)"}
# open http://localhost:8080/swagger-ui.html
```

Boundary assertions — these are what make the architecture claim true rather than aspirational:

```bash
./mvnw -q dependency:tree -pl features/dashboard/dashboard-impl | grep com.gaev   # contracts only
grep -rn "^import com\.gaev\.modulararch\..*\.impl\." features/*/*-impl/src/main/java   # no matches
grep -rn "^public " features/*/*-impl/src/main/java                              # only *FeatureConfiguration
```
