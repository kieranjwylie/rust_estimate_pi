

output_file="output.txt"
threads_low=12
threads_high=12

its_low=1
its_high=1000000000

if [ -f "$output_file" ]; then
    rm "$output_file"
fi
touch "$output_file"
echo "pi, threads, time, iterations" >> "$output_file"

its=$its_low
while [ $its -le $its_high ]; do
    its=$(( $its * 2 ))
    echo "Running with $its iterations..."
    for threads in $(seq $threads_low $threads_high); do
        echo "Running with $threads threads..."
        cargo run -- $threads $its "output.txt" >> "$output_file"
    done
done
