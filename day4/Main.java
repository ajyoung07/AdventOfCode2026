import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.io.IOException;

class Main {

	public static int findMinInstructions(String barcode) {
		// Idea: partition into substrings of length n
		for (int n = 1; n < barcode.length(); n++) {
			List<String> substrings = new ArrayList<>();
			for (int i = 0; i < barcode.length(); i += n) {
				substrings.add(barcode.substring(i, Math.min(i+n, barcode.length())));
			}

			// Pad last string with ? if needed
			String last = substrings.get(substrings.size() - 1);
			if (last.length() < n) {
				int diff = n - last.length();
				substrings.set(substrings.size() - 1, last + "?".repeat(diff));
			}
			boolean isMin = true;
			for (int j = 0; j < n && isMin; j++) {
				List<Character> nonQuestionMark = new ArrayList<>();
				for (String s : substrings) {
					char curr = s.charAt(j);
					if (curr != '?') nonQuestionMark.add(curr);
				}
				isMin = nonQuestionMark.isEmpty() || nonQuestionMark.stream().allMatch(nonQuestionMark.get(0)::equals);
			}
			if (isMin) return n;
		}
		return barcode.length();
	}

	public static void main(String[] args) {
		Path filePath = Path.of("main.txt");
		String[] lines = {};
		try {
			String content = Files.readString(filePath);
			lines = content.split("\n");
		} catch (IOException e) {
			e.printStackTrace();
			System.exit(1);
		}

		int part1 = 0;
		for (String line : lines) {
			part1 += findMinInstructions(line);
		}

		System.out.println("Part one answer: " + part1);
		System.out.println("Part two answer: " + findMinInstructions(String.join("", lines)));
	}
}
