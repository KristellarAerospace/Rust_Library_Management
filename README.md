# Library Inventory System

A command-line Rust application for managing a collection of library books. This project is an assignment in the Kristellar Aerospace Rust training program.

## Features

- Add books with an ID, title, author, category, and available or maintenance status.
- Display all books and search by ID or by a case-insensitive partial title.
- Update a book's title, author, or category; issue, return, or remove a book.
- Reject duplicate IDs, empty titles or author names, and invalid issue, return, or removal operations.

Books are stored in memory. The collection starts empty each time the application runs, and changes are lost when it exits.

## Requirements

- Rust and Cargo, using the Rust 2021 edition.
- No external dependencies or environment variables are required.

## Run the application

From the repository root, run:

```bash
cargo run --manifest-path src/Library_Inventory/Cargo.toml
```

Choose an option from the menu and follow the prompts. Book IDs must be non-negative integers that fit in a `u32`. Available books can be issued, issued books can be returned, and books under maintenance cannot be issued. Issued books must be returned before they can be removed.

## Run the tests

```bash
cargo test --manifest-path src/Library_Inventory/Cargo.toml
```

The application source and tests are in `src/Library_Inventory/src/main.rs`. The assignment description is in `src/question.md`.

---

# Rust Programming Assignments – Kristellar Aerospace

Welcome to the official Rust Programming Assignments repository of **Kristellar Aerospace Pvt. Ltd.**

This repository is maintained to track and submit programming assignments completed as part of the Rust training program.

Every employee must maintain their own dedicated Git branch and submit all weekly assignments through that branch.

---

## 1. Repository Guidelines

- Each employee must work on their own individual branch.
- The branch name must be their name in lowercase.
- All weekly assignments must be maintained in the same employee branch.
- Do not push assignment code directly to the `main` branch.
- Do not modify or push code to another employee's branch.
- Do not create separate branches for every weekly assignment.
- Always push your latest changes to your respective branch.

### Branch Structure

```text
Rust_Library_Management
│
├── main
│
├── employee_1
├── employee_2
├── employee_3
├── employee_4
│
└── ...
```

**Important:** The `main` branch is reserved for repository guidelines and administrative information. All employee assignment submissions must be pushed to their respective branches.

---

## 2. Initial Setup (First-Time Only)

Complete these steps only once.

### Step 1: Clone the Repository

Open your terminal or VS Code terminal and execute:

```bash
git clone https://github.com/KristellarAerospace/Rust_Library_Management.git
```

### Step 2: Navigate to the Project

```bash
cd Rust_Library_Management
```

### Step 3: Create Your Personal Branch

Replace `your_name` with your name in lowercase.

```bash
git switch -c your_name
```

Example:

```bash
git switch -c manisha
```

### Step 4: Push Your Branch to GitHub

```bash
git push -u origin your_name
```

Your personal branch is now available in the organization's GitHub repository.

---

## 3. Submitting Weekly Assignments

For every subsequent weekly assignment, follow these steps.

### Step 1: Ensure You Are on Your Own Branch

```bash
git branch
```

The currently active branch will have an asterisk (`*`) beside its name.

If you are not on your personal branch:

```bash
git switch your_name
```

### Step 2: Add Your Assignment Files

Place your assignment files inside the repository folder.

Organize your work using separate folders for each week.

Recommended structure:

```text
Rust_Library_Management/
│
├── Week_1/
│   ├── src/
│   └── ...
│
├── Week_2/
│   ├── src/
│   └── ...
│
├── Week_3/
│   ├── src/
│   └── ...
│
└── ...
```

### Step 3: Stage Your Changes

```bash
git add .
```

### Step 4: Commit Your Changes

Use a meaningful commit message.

```bash
git commit -m "Week 1 assignment submission"
```

For subsequent assignments:

```bash
git commit -m "Week 2 assignment submission"
```

### Step 5: Push Your Assignment

```bash
git push
```

Your assignment will now be available in your personal branch on GitHub.

---

## 4. Important Rules

1. Every employee must maintain exactly one personal branch for all weekly assignments.
2. Branch names must be lowercase and should represent the employee's name.
3. Do not push directly to `main`.
4. Do not push assignments to another employee's branch.
5. Keep weekly assignments organized in separate folders.
6. Commit and push your work after completing each assignment.
7. Ensure your code is properly formatted and executable before submission.
8. Do not delete or overwrite previously submitted weekly assignments.
9. Do not merge your personal branch into `main` unless explicitly instructed.
10. Keep your branch updated with every subsequent assignment.

---

## 5. Submission Verification

After pushing your assignment, verify the following:

- Your personal branch is visible in the GitHub repository.
- Your weekly assignment folder is present.
- All required source files have been pushed.
- Your latest commit is visible in the commit history.

---

## 6. Git Commands – Quick Reference

| Purpose | Command |
|---|---|
| Clone repository | `git clone <repository-url>` |
| Navigate to project | `cd Rust_Library_Management` |
| Create branch | `git switch -c your_name` |
| Switch branch | `git switch your_name` |
| Check current branch | `git branch` |
| Check file changes | `git status` |
| Stage changes | `git add .` |
| Commit changes | `git commit -m "message"` |
| Push first time | `git push -u origin your_name` |
| Push subsequent changes | `git push` |

---

**Repository:** https://github.com/KristellarAerospace/Rust_Library_Management

**Happy Coding!**

*Kristellar Aerospace Pvt. Ltd. – Rust Training Program*
