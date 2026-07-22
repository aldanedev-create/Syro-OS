# Syro OS ABI Stability Policy

## Overview

The Syro OS ABI is a contract between the kernel and user-space applications. This document defines the stability guarantees and compatibility requirements.

## ABI Versioning

### Version Scheme

The ABI follows **Semantic Versioning (MAJOR.MINOR.PATCH)**:

| Component | Guarantee |
|-----------|-----------|
| **MAJOR** | Breaking changes (incompatible) |
| **MINOR** | New features (backward compatible) |
| **PATCH** | Bug fixes (backward compatible) |

### Current Version
