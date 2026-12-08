import { describe, expect, it } from "vitest";
import { APP_NAME, brand } from "./brand";

describe("brand", () => {
  it("renames the product in copy", () => {
    expect(brand("Welcome to kindling")).toBe("Welcome to Arnora Writer");
    expect(brand("Quit Kindling")).toBe("Quit Arnora Writer");
    expect(brand("kindling compared your project.")).toBe("Arnora Writer compared your project.");
    expect(brand("Keep kindling versions")).toBe(`Keep ${APP_NAME} versions`);
  });

  it("leaves file formats, ids and other words alone", () => {
    expect(brand("Open a .kindling-review file")).toBe("Open a .kindling-review file");
    expect(brand("kindling-editorial")).toBe("kindling-editorial");
    expect(brand("kindling:sync")).toBe("kindling:sync");
    expect(brand("kindlings and kindlingwood")).toBe("kindlings and kindlingwood");
    expect(brand("No brand here")).toBe("No brand here");
  });
});
